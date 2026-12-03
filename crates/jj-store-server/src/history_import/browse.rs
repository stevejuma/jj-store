use super::*;
use sha2::{Digest, Sha256};

#[derive(Clone)]
pub(super) struct ReadAccess {
    pub host: RepositoryHost,
    pub admission: CaptureAdmission,
    pub home: PathBuf,
    cache: PathBuf,
}

impl HistoryOwner {
    pub(super) fn read_access(&self) -> ReadAccess {
        ReadAccess {
            host: self.host.clone(),
            admission: self.admission.clone(),
            home: self.home.clone(),
            cache: self.path.with_extension("redaction"),
        }
    }

    pub(super) async fn scan(
        &self,
        actor: PrincipalId,
        harness: HistoryHarness,
    ) -> Result<(Vec<Candidate>, bool)> {
        let permit = self
            .read_slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| Error::Busy)?;
        let home = self.home.clone();
        let codex_home = self.codex_home.clone();
        let (sources, limited, _permit) = tokio::task::spawn_blocking(move || {
            let (sources, limited) = sources::discover(harness, &home, codex_home.as_deref())?;
            let inspected = sources
                .into_iter()
                .filter_map(|source| {
                    let metadata = source.metadata(&home).ok()?;
                    Some((source, metadata))
                })
                .collect::<Vec<_>>();
            Ok::<_, jj_store_capture::CaptureError>((inspected, limited, permit))
        })
        .await
        .map_err(|_| Error::Unavailable)?
        .map_err(|_| Error::Unavailable)?;
        let mut candidates = Vec::new();
        for (source, metadata) in sources {
            let Some(directory) = metadata.directory.to_str() else {
                continue;
            };
            let Ok(proof) = self.admission.inspect(directory).await else {
                continue;
            };
            if self
                .bind(actor, std::slice::from_ref(&proof))
                .await
                .is_err()
            {
                continue;
            }
            let default_title = match harness {
                HistoryHarness::Codex => "Codex session",
                HistoryHarness::Cursor => "Cursor session",
                HistoryHarness::OpenCode => "OpenCode session",
            };
            // Source titles may include prompt text. Resolving a row uses only fixed,
            // public labels; title derivation belongs to an admitted preview.
            let public = HistorySource {
                selector: id()?,
                repository: proof.workspace.repository,
                title: default_title.to_owned(),
                updated_at_millis: metadata
                    .updated
                    .filter(|ms| (0..=253402300799999).contains(ms)),
            };
            let source_identity = source_identity(&source, &metadata);
            candidates.push(Candidate {
                source,
                proof,
                harness,
                source_identity,
                metadata: public,
            });
        }
        candidates.sort_by_key(|source| std::cmp::Reverse(source.metadata.updated_at_millis));
        Ok((candidates, limited))
    }

    pub(super) async fn browse(
        &self,
        actor: PrincipalId,
        query: HistorySourceQuery,
    ) -> Result<HistorySourcePage> {
        let _guard = self.command.lock().await;
        self.enabled()?;
        if let Some(cursor) = query.cursor {
            if !valid_id(&cursor) {
                return Err(Error::Invalid);
            }
            let mut state = self.state.lock().await;
            let page = state
                .pages
                .remove(&cursor)
                .filter(|page| page.harness == query.harness && page.expires > Instant::now())
                .ok_or(Error::SourceStale)?;
            return state.page(query.harness, page.items, page.limited);
        }
        let (candidates, limited) = self.scan(actor, query.harness).await?;
        let mut state = self.state.lock().await;
        let items = candidates
            .iter()
            .map(|candidate| candidate.metadata.clone())
            .collect();
        state
            .sources
            .retain(|_, value| value.harness != query.harness);
        state
            .pages
            .retain(|_, page| page.harness != query.harness && page.expires > Instant::now());
        for candidate in candidates {
            state
                .sources
                .insert(candidate.metadata.selector.clone(), candidate);
        }
        state.page(query.harness, items, limited)
    }

    pub(super) async fn start_preview(
        &self,
        actor: PrincipalId,
        selector: &str,
    ) -> Result<HistoryPreviewHandle> {
        let _guard = self.command.lock().await;
        self.enabled()?;
        if !valid_id(selector) {
            return Err(Error::Invalid);
        }
        let mut state = self.state.lock().await;
        state.previews.retain(|_, slot| {
            let current = slot.expires > Instant::now();
            if !current {
                slot.cancelled.store(true, Ordering::Release);
            }
            current
        });
        if state.previews.len() == MAX_RESIDENT_PREVIEWS {
            return Err(Error::Capacity);
        }
        let candidate = state
            .sources
            .get(selector)
            .cloned()
            .ok_or(Error::SourceStale)?;
        let permit = self
            .read_slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| Error::Busy)?;
        let preview = id()?;
        let cancelled = Arc::new(AtomicBool::new(false));
        state.previews.insert(
            preview.clone(),
            PreviewSlot {
                actor,
                candidate: candidate.clone(),
                cancelled: cancelled.clone(),
                expires: Instant::now() + EXPIRE,
                result: None,
                presented: false,
            },
        );
        let access = self.read_access();
        let owner = self.state.clone();
        let handle = preview.clone();
        tokio::spawn(async move {
            let result = access
                .prepare(actor, candidate, cancelled)
                .await
                .map(Arc::new);
            if let Some(slot) = owner.lock().await.previews.get_mut(&handle) {
                slot.result = Some(result);
            }
            drop(permit);
        });
        Ok(HistoryPreviewHandle { preview })
    }

    pub(super) async fn preview_page(
        &self,
        actor: PrincipalId,
        query: HistoryPreviewQuery,
    ) -> Result<HistoryPreviewPage> {
        let _guard = self.command.lock().await;
        self.enabled()?;
        if !valid_id(&query.preview) || query.offset > 256 {
            return Err(Error::Invalid);
        }
        let mut state = self.state.lock().await;
        let slot = state
            .previews
            .get_mut(&query.preview)
            .filter(|slot| slot.expires > Instant::now() && slot.actor == actor)
            .ok_or(Error::SourceStale)?;
        let mut page = HistoryPreviewPage {
            preview: query.preview,
            repository: slot.candidate.proof.workspace.repository,
            offset: query.offset,
            entries: vec![],
            next: None,
            reading: slot.result.is_none(),
            ready_to_import: false,
        };
        if let Some(result) = &slot.result {
            let prepared = result.as_ref().map_err(|error| *error)?;
            self.bind(actor, &prepared.proofs).await?;
            if query.offset > prepared.entries.len() {
                return Err(Error::Invalid);
            }
            let end = (query.offset + PREVIEW_PAGE_SIZE).min(prepared.entries.len());
            page.entries
                .extend_from_slice(&prepared.entries[query.offset..end]);
            page.next = (end < prepared.entries.len()).then_some(end);
            page.ready_to_import = page.next.is_none();
            slot.presented |= page.ready_to_import;
        }
        Ok(page)
    }
}

impl State {
    fn page(
        &mut self,
        harness: HistoryHarness,
        mut items: Vec<HistorySource>,
        limited: bool,
    ) -> Result<HistorySourcePage> {
        let next = if items.len() > PAGE_SIZE {
            let token = id()?;
            let rest = items.split_off(PAGE_SIZE);
            self.pages.insert(
                token.clone(),
                BrowsePage {
                    harness,
                    items: rest,
                    limited,
                    expires: Instant::now() + EXPIRE,
                },
            );
            Some(token)
        } else {
            None
        };
        Ok(HistorySourcePage {
            sources: items,
            next,
            limited,
        })
    }
}

impl ReadAccess {
    pub(super) async fn prepare(
        &self,
        actor: PrincipalId,
        candidate: Candidate,
        cancelled: Arc<AtomicBool>,
    ) -> Result<Prepared> {
        authorize(
            &self.host,
            &self.admission,
            actor,
            std::slice::from_ref(&candidate.proof),
        )
        .await?;
        let source = candidate.source.clone();
        let home = self.home.clone();
        let cache = self.cache.clone();
        let workspace = PathBuf::from(&candidate.proof.workspace.path);
        let expected_directory = candidate.proof.directory.clone();
        let expected_identity = candidate.source_identity;
        let read = tokio::task::spawn_blocking(move || {
            let metadata = source.metadata(&home)?;
            if metadata.directory.to_str() != Some(expected_directory.as_str())
                || source_identity(&source, &metadata) != expected_identity
            {
                return Err("source identity changed".into());
            }
            let privacy =
                TranscriptSanitizer::new(&workspace, &home, &std::env::temp_dir(), &cache)?;
            preview::read(&source, &home, &privacy, &|| {
                if cancelled.load(Ordering::Acquire) {
                    Err("preview closed".into())
                } else {
                    Ok(())
                }
            })
        })
        .await
        .map_err(|_| Error::Unavailable)?
        .map_err(|_| Error::SourceStale)?;
        let mut proofs = Vec::new();
        for directory in read.directories {
            let proof = self
                .admission
                .inspect(directory.to_str().ok_or(Error::Denied)?)
                .await
                .map_err(|_| Error::SourceStale)?;
            if proof.workspace.repository != candidate.metadata.repository {
                return Err(Error::Denied);
            }
            proofs.push(proof);
        }
        authorize(&self.host, &self.admission, actor, &proofs).await?;
        publication::prepare_batch(&candidate, read.digest, read.entries, proofs)
    }
}

pub(super) fn source_identity(source: &sources::Source, metadata: &sources::Metadata) -> [u8; 32] {
    let mut hash = Sha256::new_with_prefix(b"jj-store/local-history-source/v1\0");
    let (device, inode) = source.physical();
    hash.update(device.to_be_bytes());
    hash.update(inode.to_be_bytes());
    hash.update(metadata.binding);
    hash.update(metadata.session.as_bytes());
    hash.finalize().into()
}

pub(super) async fn authorize(
    host: &RepositoryHost,
    admission: &CaptureAdmission,
    actor: PrincipalId,
    proofs: &[VerifiedCaptureWorkspace],
) -> Result<NativeRequest> {
    let repository = proofs.first().ok_or(Error::Denied)?.workspace.repository;
    let native = host
        .endpoint(repository)
        .and_then(|endpoint| endpoint.bind_local_trusted(actor, Permission::Write))
        .map_err(native_failure)?;
    native.authorize(true).await.map_err(native_failure)?;
    for proof in proofs {
        if proof.workspace.repository != repository {
            return Err(Error::Denied);
        }
        admission
            .revalidate(proof)
            .await
            .map_err(|_| Error::SourceStale)?;
    }
    Ok(native)
}
