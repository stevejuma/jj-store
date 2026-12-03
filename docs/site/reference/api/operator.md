# Operator settings and access

Generated from OpenAPI. See [transport semantics](../transport.md), [capabilities](../capabilities.md) and [data types](types.md).

## GET /v1/operator/access

Requires a current operator credential. Reports independent manage-agents, manage-configuration and manage-identities capabilities without requiring directory enrollment; grants no execution or repository authority.

```text
{
  "operationId": "operator_access",
  "tags": [
    "administration"
  ],
  "description": "Requires a current operator credential. Reports independent manage-agents, manage-configuration and manage-identities capabilities without requiring directory enrollment; grants no execution or repository authority.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/OperatorAccess"
          }
        }
      }
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "401": {
      "description": "Missing repository Bearer credential.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "405": {
      "description": "Unsupported method.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "408": {
      "description": "Native query canceled.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "410": {
      "description": "Index task expired or was lost on server restart.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "413": {
      "description": "Request or response resource limit exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "415": {
      "description": "Unsupported request media type or content encoding.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "504": {
      "description": "Request or response deadline exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## HEAD /v1/operator/access

Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.

```text
{
  "operationId": "operator_access_head",
  "tags": [
    "administration"
  ],
  "description": "Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot."
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor."
    },
    "401": {
      "description": "Missing repository Bearer credential."
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin."
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route."
    },
    "405": {
      "description": "Unsupported method."
    },
    "408": {
      "description": "Native query canceled."
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index."
    },
    "410": {
      "description": "Index task expired or was lost on server restart."
    },
    "413": {
      "description": "Request or response resource limit exceeded."
    },
    "415": {
      "description": "Unsupported request media type or content encoding."
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history."
    },
    "504": {
      "description": "Request or response deadline exceeded."
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## GET /v1/operator/agents

Requires fresh manage-agents operator permission on an authenticated native deployment. Reads saved and effective definitions and enrolled principals. Conditional saves replace only remote_agents in the private TOML file; activation requires a server restart. Unknown saves must be checked by reading saved state, never blindly replayed.

```text
{
  "operationId": "operator_agents",
  "tags": [
    "administration"
  ],
  "description": "Requires fresh manage-agents operator permission on an authenticated native deployment. Reads saved and effective definitions and enrolled principals. Conditional saves replace only remote_agents in the private TOML file; activation requires a server restart. Unknown saves must be checked by reading saved state, never blindly replayed.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ServerAgentAdministrationStatus"
          }
        }
      }
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "401": {
      "description": "Missing repository Bearer credential.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "405": {
      "description": "Unsupported method.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "408": {
      "description": "Native query canceled.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "410": {
      "description": "Index task expired or was lost on server restart.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "413": {
      "description": "Request or response resource limit exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "415": {
      "description": "Unsupported request media type or content encoding.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "504": {
      "description": "Request or response deadline exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## HEAD /v1/operator/agents

Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.

```text
{
  "operationId": "operator_agents_head",
  "tags": [
    "administration"
  ],
  "description": "Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot."
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor."
    },
    "401": {
      "description": "Missing repository Bearer credential."
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin."
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route."
    },
    "405": {
      "description": "Unsupported method."
    },
    "408": {
      "description": "Native query canceled."
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index."
    },
    "410": {
      "description": "Index task expired or was lost on server restart."
    },
    "413": {
      "description": "Request or response resource limit exceeded."
    },
    "415": {
      "description": "Unsupported request media type or content encoding."
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history."
    },
    "504": {
      "description": "Request or response deadline exceeded."
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## POST /v1/operator/agents

Requires fresh manage-agents operator permission on an authenticated native deployment. Reads saved and effective definitions and enrolled principals. Conditional saves replace only remote_agents in the private TOML file; activation requires a server restart. Unknown saves must be checked by reading saved state, never blindly replayed.

```text
{
  "operationId": "operator_agents_save",
  "tags": [
    "administration"
  ],
  "description": "Requires fresh manage-agents operator permission on an authenticated native deployment. Reads saved and effective definitions and enrolled principals. Conditional saves replace only remote_agents in the private TOML file; activation requires a server restart. Unknown saves must be checked by reading saved state, never blindly replayed.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ServerAgentAdministrationStatus"
          }
        }
      }
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "401": {
      "description": "Missing repository Bearer credential.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "405": {
      "description": "Unsupported method.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "408": {
      "description": "Native query canceled.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "410": {
      "description": "Index task expired or was lost on server restart.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "413": {
      "description": "Request or response resource limit exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "415": {
      "description": "Unsupported request media type or content encoding.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "504": {
      "description": "Request or response deadline exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ],
  "requestBody": {
    "required": true,
    "content": {
      "application/json": {
        "schema": {
          "type": "object",
          "properties": {
            "expected_revision": {
              "type": "string"
            },
            "configuration": {
              "type": [
                "object",
                "null"
              ],
              "properties": {
                "acp_executable": {
                  "type": "string"
                },
                "jj_executable": {
                  "type": "string"
                },
                "agents": {
                  "type": "array",
                  "items": {
                    "type": "object",
                    "properties": {
                      "setup": {
                        "type": "object",
                        "properties": {
                          "id": {
                            "type": "string"
                          },
                          "name": {
                            "type": "string"
                          },
                          "avatar": {
                            "type": "string"
                          },
                          "description": {
                            "type": "string",
                            "default": ""
                          },
                          "instructions": {
                            "type": "string"
                          },
                          "runner": {
                            "type": "string"
                          },
                          "preferences": {
                            "type": "object",
                            "properties": {
                              "model": {
                                "type": [
                                  "string",
                                  "null"
                                ]
                              },
                              "effort": {
                                "type": [
                                  "string",
                                  "null"
                                ]
                              },
                              "mode": {
                                "type": [
                                  "string",
                                  "null"
                                ]
                              }
                            },
                            "additionalProperties": false
                          },
                          "options": {
                            "type": "object",
                            "properties": {
                              "inherit_defaults": {
                                "type": "boolean",
                                "default": false
                              },
                              "provider": {
                                "type": [
                                  "string",
                                  "null"
                                ],
                                "default": null
                              },
                              "endpoint": {
                                "type": [
                                  "string",
                                  "null"
                                ],
                                "default": null
                              },
                              "account": {
                                "type": [
                                  "string",
                                  "null"
                                ]
                              },
                              "environment": {
                                "type": "object",
                                "additionalProperties": {
                                  "oneOf": [
                                    {
                                      "type": "object",
                                      "properties": {
                                        "source": {
                                          "type": "string",
                                          "const": "literal"
                                        },
                                        "value": {
                                          "type": "string"
                                        }
                                      },
                                      "required": [
                                        "source",
                                        "value"
                                      ],
                                      "additionalProperties": false
                                    },
                                    {
                                      "type": "object",
                                      "properties": {
                                        "source": {
                                          "type": "string",
                                          "const": "environment"
                                        },
                                        "value": {
                                          "type": "string"
                                        }
                                      },
                                      "required": [
                                        "source",
                                        "value"
                                      ],
                                      "additionalProperties": false
                                    },
                                    {
                                      "type": "object",
                                      "properties": {
                                        "source": {
                                          "type": "string",
                                          "const": "keychain"
                                        },
                                        "value": {
                                          "type": "string"
                                        }
                                      },
                                      "required": [
                                        "source",
                                        "value"
                                      ],
                                      "additionalProperties": false
                                    },
                                    {
                                      "type": "object",
                                      "properties": {
                                        "source": {
                                          "type": "string",
                                          "const": "unset"
                                        }
                                      },
                                      "required": [
                                        "source"
                                      ],
                                      "additionalProperties": false
                                    }
                                  ]
                                },
                                "default": {}
                              }
                            },
                            "additionalProperties": false,
                            "default": {
                              "inherit_defaults": false,
                              "provider": null,
                              "endpoint": null,
                              "environment": {}
                            }
                          }
                        },
                        "additionalProperties": false,
                        "required": [
                          "id",
                          "name",
                          "avatar",
                          "instructions",
                          "runner",
                          "preferences"
                        ]
                      },
                      "principals": {
                        "type": "array",
                        "uniqueItems": true,
                        "items": {
                          "type": "string",
                          "pattern": "^[0-9a-f]{32}$",
                          "minLength": 32,
                          "maxLength": 32
                        }
                      }
                    },
                    "additionalProperties": false,
                    "required": [
                      "setup",
                      "principals"
                    ]
                  }
                }
              },
              "additionalProperties": false,
              "required": [
                "acp_executable",
                "jj_executable",
                "agents"
              ]
            }
          },
          "additionalProperties": false,
          "required": [
            "expected_revision"
          ]
        }
      }
    }
  }
}
```

## GET /v1/operator/settings

Requires fresh manage-configuration operator permission on an authenticated deployment. Reads and conditionally saves bounded service, protection and replication settings while workflow hosts and launch-owned infrastructure remain local-only. Saved changes require an explicit supported reload or restart.

```text
{
  "operationId": "operator_server_settings",
  "tags": [
    "administration"
  ],
  "description": "Requires fresh manage-configuration operator permission on an authenticated deployment. Reads and conditionally saves bounded service, protection and replication settings while workflow hosts and launch-owned infrastructure remain local-only. Saved changes require an explicit supported reload or restart.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/LocalServerSettings"
          }
        }
      }
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "401": {
      "description": "Missing repository Bearer credential.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "405": {
      "description": "Unsupported method.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "408": {
      "description": "Native query canceled.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "410": {
      "description": "Index task expired or was lost on server restart.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "413": {
      "description": "Request or response resource limit exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "415": {
      "description": "Unsupported request media type or content encoding.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "504": {
      "description": "Request or response deadline exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## HEAD /v1/operator/settings

Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.

```text
{
  "operationId": "operator_server_settings_head",
  "tags": [
    "administration"
  ],
  "description": "Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot."
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor."
    },
    "401": {
      "description": "Missing repository Bearer credential."
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin."
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route."
    },
    "405": {
      "description": "Unsupported method."
    },
    "408": {
      "description": "Native query canceled."
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index."
    },
    "410": {
      "description": "Index task expired or was lost on server restart."
    },
    "413": {
      "description": "Request or response resource limit exceeded."
    },
    "415": {
      "description": "Unsupported request media type or content encoding."
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history."
    },
    "504": {
      "description": "Request or response deadline exceeded."
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ]
}
```

## POST /v1/operator/settings

Requires fresh manage-configuration operator permission on an authenticated deployment. Reads and conditionally saves bounded service, protection and replication settings while workflow hosts and launch-owned infrastructure remain local-only. Saved changes require an explicit supported reload or restart.

```text
{
  "operationId": "operator_server_save_settings",
  "tags": [
    "administration"
  ],
  "description": "Requires fresh manage-configuration operator permission on an authenticated deployment. Reads and conditionally saves bounded service, protection and replication settings while workflow hosts and launch-owned infrastructure remain local-only. Saved changes require an explicit supported reload or restart.",
  "parameters": [],
  "responses": {
    "200": {
      "description": "Authorized result at the reported snapshot.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/LocalServerSettings"
          }
        }
      }
    },
    "400": {
      "description": "Invalid request, unknown query field or invalid cursor.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "401": {
      "description": "Missing repository Bearer credential.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "403": {
      "description": "Access denied, including revoked credentials or disallowed Origin.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "404": {
      "description": "Object not committed in the selected snapshot or unknown route.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "405": {
      "description": "Unsupported method.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "408": {
      "description": "Native query canceled.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "409": {
      "description": "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "410": {
      "description": "Index task expired or was lost on server restart.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "413": {
      "description": "Request or response resource limit exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "415": {
      "description": "Unsupported request media type or content encoding.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "503": {
      "description": "Busy, unavailable, corrupt or incomplete history.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    },
    "504": {
      "description": "Request or response deadline exceeded.",
      "content": {
        "application/json": {
          "schema": {
            "$ref": "#/components/schemas/ErrorBody"
          }
        }
      }
    }
  },
  "x-jj-store-query-schema": {
    "type": "object",
    "additionalProperties": false
  },
  "security": [
    {
      "repositoryBearer": []
    }
  ],
  "requestBody": {
    "required": true,
    "content": {
      "application/json": {
        "schema": {
          "type": "object",
          "properties": {
            "version": {
              "type": "integer",
              "format": "uint32",
              "minimum": 0
            },
            "expected_revision": {
              "type": "string",
              "pattern": "^[0-9a-f]{64}$"
            },
            "update": {
              "oneOf": [
                {
                  "type": "object",
                  "properties": {
                    "section": {
                      "type": "string",
                      "const": "service"
                    },
                    "configuration": {
                      "type": "object",
                      "properties": {
                        "concurrent_requests": {
                          "type": "integer",
                          "format": "uint",
                          "minimum": 0
                        },
                        "request_seconds": {
                          "type": "integer",
                          "format": "uint64",
                          "minimum": 0
                        },
                        "max_blob_bytes": {
                          "type": "integer",
                          "format": "uint64",
                          "minimum": 0
                        },
                        "inventory_nodes": {
                          "type": "integer",
                          "format": "uint",
                          "minimum": 0
                        }
                      },
                      "additionalProperties": false,
                      "required": [
                        "concurrent_requests",
                        "request_seconds",
                        "max_blob_bytes",
                        "inventory_nodes"
                      ]
                    }
                  },
                  "required": [
                    "section",
                    "configuration"
                  ],
                  "additionalProperties": false
                },
                {
                  "type": "object",
                  "properties": {
                    "section": {
                      "type": "string",
                      "const": "protection"
                    },
                    "configuration": {
                      "type": "object",
                      "properties": {
                        "bookmarks": {
                          "type": "array",
                          "uniqueItems": true,
                          "items": {
                            "type": "string"
                          }
                        },
                        "commits": {
                          "type": "array",
                          "uniqueItems": true,
                          "items": {
                            "type": "string",
                            "pattern": "^[0-9a-f]{128}$",
                            "minLength": 128,
                            "maxLength": 128
                          }
                        }
                      },
                      "additionalProperties": false,
                      "required": [
                        "bookmarks",
                        "commits"
                      ]
                    }
                  },
                  "required": [
                    "section",
                    "configuration"
                  ],
                  "additionalProperties": false
                },
                {
                  "type": "object",
                  "properties": {
                    "section": {
                      "type": "string",
                      "const": "sync"
                    },
                    "configuration": {
                      "type": "array",
                      "items": {
                        "type": "object",
                        "properties": {
                          "repository": {
                            "type": "string",
                            "pattern": "^[0-9a-f]{32}$",
                            "minLength": 32,
                            "maxLength": 32
                          },
                          "upstream": {
                            "type": "string"
                          },
                          "insecure_loopback": {
                            "type": "boolean"
                          },
                          "token_environment": {
                            "type": "string"
                          },
                          "ca_certificate": {
                            "type": [
                              "string",
                              "null"
                            ]
                          },
                          "limits": {
                            "type": "object",
                            "properties": {
                              "max_batch_origins": {
                                "type": "integer",
                                "format": "uint",
                                "minimum": 0
                              },
                              "max_closure_entries": {
                                "type": "integer",
                                "format": "uint",
                                "minimum": 0
                              },
                              "max_objects_per_step": {
                                "type": "integer",
                                "format": "uint",
                                "minimum": 0
                              },
                              "max_bytes_per_step": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "max_native_object_bytes": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "poll_millis": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "retry_initial_millis": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "retry_max_seconds": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "circuit_failures": {
                                "type": "integer",
                                "format": "uint",
                                "minimum": 0
                              },
                              "circuit_cooldown_seconds": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              },
                              "timeout_seconds": {
                                "type": "integer",
                                "format": "uint64",
                                "minimum": 0
                              }
                            },
                            "additionalProperties": false,
                            "required": [
                              "max_batch_origins",
                              "max_closure_entries",
                              "max_objects_per_step",
                              "max_bytes_per_step",
                              "max_native_object_bytes",
                              "poll_millis",
                              "retry_initial_millis",
                              "retry_max_seconds",
                              "circuit_failures",
                              "circuit_cooldown_seconds",
                              "timeout_seconds"
                            ]
                          }
                        },
                        "additionalProperties": false,
                        "required": [
                          "repository",
                          "upstream",
                          "insecure_loopback",
                          "token_environment",
                          "limits"
                        ]
                      }
                    }
                  },
                  "required": [
                    "section",
                    "configuration"
                  ],
                  "additionalProperties": false
                },
                {
                  "type": "object",
                  "properties": {
                    "section": {
                      "type": "string",
                      "const": "workflow"
                    },
                    "configuration": {
                      "type": "object",
                      "properties": {
                        "admitted": {
                          "type": "array",
                          "uniqueItems": true,
                          "items": {
                            "type": "string",
                            "pattern": "^[0-9a-f]{32}$",
                            "minLength": 32,
                            "maxLength": 32
                          }
                        },
                        "local": {
                          "type": [
                            "object",
                            "null"
                          ],
                          "properties": {
                            "enabled": {
                              "type": "boolean"
                            },
                            "configuration": {
                              "anyOf": [
                                {
                                  "type": "object",
                                  "properties": {
                                    "version": {
                                      "type": "integer",
                                      "format": "uint32",
                                      "minimum": 0
                                    },
                                    "host": {
                                      "type": "string"
                                    },
                                    "principal": {
                                      "type": "string",
                                      "pattern": "^[0-9a-f]{32}$",
                                      "minLength": 32,
                                      "maxLength": 32
                                    },
                                    "home": {
                                      "type": "string"
                                    },
                                    "state_dir": {
                                      "type": "string"
                                    },
                                    "jj_executable": {
                                      "type": "string"
                                    },
                                    "allowed_owners": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string",
                                        "pattern": "^[0-9a-f]{32}$",
                                        "minLength": 32,
                                        "maxLength": 32
                                      }
                                    },
                                    "labels": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string"
                                      },
                                      "default": []
                                    },
                                    "sources": {
                                      "type": "array",
                                      "items": {
                                        "type": "object",
                                        "properties": {
                                          "repository": {
                                            "type": "string",
                                            "pattern": "^[0-9a-f]{32}$",
                                            "minLength": 32,
                                            "maxLength": 32
                                          },
                                          "workspace": {
                                            "type": "string"
                                          },
                                          "target_id": {
                                            "type": [
                                              "string",
                                              "null"
                                            ]
                                          }
                                        },
                                        "additionalProperties": false,
                                        "required": [
                                          "repository",
                                          "workspace"
                                        ]
                                      }
                                    },
                                    "commands": {
                                      "type": "object",
                                      "additionalProperties": {
                                        "type": "object",
                                        "properties": {
                                          "program": {
                                            "type": "string"
                                          },
                                          "args": {
                                            "type": "array",
                                            "items": {
                                              "type": "string"
                                            },
                                            "default": []
                                          },
                                          "environment": {
                                            "type": "object",
                                            "additionalProperties": {
                                              "type": "string"
                                            },
                                            "default": {}
                                          },
                                          "secrets": {
                                            "description": "Destination variable to operator environment reference; values are never persisted.",
                                            "type": "object",
                                            "additionalProperties": {
                                              "type": "string"
                                            },
                                            "default": {}
                                          },
                                          "artifacts": {
                                            "type": "array",
                                            "items": {
                                              "type": "string"
                                            },
                                            "default": []
                                          }
                                        },
                                        "additionalProperties": false,
                                        "required": [
                                          "program"
                                        ]
                                      },
                                      "default": {}
                                    },
                                    "forgejo": {
                                      "type": [
                                        "object",
                                        "null"
                                      ],
                                      "properties": {
                                        "program": {
                                          "type": "string"
                                        },
                                        "docker_program": {
                                          "type": "string"
                                        },
                                        "image": {
                                          "type": "string"
                                        },
                                        "architecture": {
                                          "type": "string",
                                          "default": ""
                                        },
                                        "environment": {
                                          "type": "object",
                                          "additionalProperties": {
                                            "type": "string"
                                          },
                                          "default": {}
                                        },
                                        "secrets": {
                                          "type": "object",
                                          "additionalProperties": {
                                            "type": "string"
                                          },
                                          "default": {}
                                        }
                                      },
                                      "additionalProperties": false,
                                      "required": [
                                        "program",
                                        "docker_program",
                                        "image"
                                      ]
                                    },
                                    "agents": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string"
                                      },
                                      "default": []
                                    },
                                    "agent_endpoint": {
                                      "type": [
                                        "object",
                                        "null"
                                      ],
                                      "properties": {
                                        "url": {
                                          "type": "string"
                                        },
                                        "local": {
                                          "type": "boolean"
                                        },
                                        "token_environment": {
                                          "type": [
                                            "string",
                                            "null"
                                          ]
                                        }
                                      },
                                      "additionalProperties": false,
                                      "required": [
                                        "url",
                                        "local"
                                      ]
                                    },
                                    "poll_millis": {
                                      "type": "integer",
                                      "format": "uint64",
                                      "minimum": 0,
                                      "default": 1000
                                    }
                                  },
                                  "additionalProperties": false,
                                  "required": [
                                    "version",
                                    "host",
                                    "principal",
                                    "home",
                                    "state_dir",
                                    "jj_executable",
                                    "allowed_owners",
                                    "sources"
                                  ]
                                },
                                {
                                  "description": "Managed execution settings; attachment paths come from installation discovery.",
                                  "type": "object",
                                  "properties": {
                                    "version": {
                                      "type": "integer",
                                      "format": "uint32",
                                      "minimum": 0
                                    },
                                    "host": {
                                      "type": "string"
                                    },
                                    "labels": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string"
                                      },
                                      "default": []
                                    },
                                    "commands": {
                                      "type": "object",
                                      "additionalProperties": {
                                        "type": "object",
                                        "properties": {
                                          "program": {
                                            "type": "string"
                                          },
                                          "args": {
                                            "type": "array",
                                            "items": {
                                              "type": "string"
                                            },
                                            "default": []
                                          },
                                          "environment": {
                                            "type": "object",
                                            "additionalProperties": {
                                              "type": "string"
                                            },
                                            "default": {}
                                          },
                                          "secrets": {
                                            "description": "Destination variable to operator environment reference; values are never persisted.",
                                            "type": "object",
                                            "additionalProperties": {
                                              "type": "string"
                                            },
                                            "default": {}
                                          },
                                          "artifacts": {
                                            "type": "array",
                                            "items": {
                                              "type": "string"
                                            },
                                            "default": []
                                          }
                                        },
                                        "additionalProperties": false,
                                        "required": [
                                          "program"
                                        ]
                                      },
                                      "default": {}
                                    },
                                    "forgejo": {
                                      "type": [
                                        "object",
                                        "null"
                                      ],
                                      "properties": {
                                        "program": {
                                          "type": "string"
                                        },
                                        "docker_program": {
                                          "type": "string"
                                        },
                                        "image": {
                                          "type": "string"
                                        },
                                        "architecture": {
                                          "type": "string",
                                          "default": ""
                                        },
                                        "environment": {
                                          "type": "object",
                                          "additionalProperties": {
                                            "type": "string"
                                          },
                                          "default": {}
                                        },
                                        "secrets": {
                                          "type": "object",
                                          "additionalProperties": {
                                            "type": "string"
                                          },
                                          "default": {}
                                        }
                                      },
                                      "additionalProperties": false,
                                      "required": [
                                        "program",
                                        "docker_program",
                                        "image"
                                      ]
                                    },
                                    "agents": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string"
                                      },
                                      "default": []
                                    },
                                    "agent_endpoint": {
                                      "type": [
                                        "object",
                                        "null"
                                      ],
                                      "properties": {
                                        "url": {
                                          "type": "string"
                                        },
                                        "local": {
                                          "type": "boolean"
                                        },
                                        "token_environment": {
                                          "type": [
                                            "string",
                                            "null"
                                          ]
                                        }
                                      },
                                      "additionalProperties": false,
                                      "required": [
                                        "url",
                                        "local"
                                      ]
                                    },
                                    "allowed_owners": {
                                      "type": "array",
                                      "uniqueItems": true,
                                      "items": {
                                        "type": "string",
                                        "pattern": "^[0-9a-f]{32}$",
                                        "minLength": 32,
                                        "maxLength": 32
                                      },
                                      "default": []
                                    },
                                    "state_dir": {
                                      "type": [
                                        "string",
                                        "null"
                                      ]
                                    },
                                    "jj_executable": {
                                      "type": [
                                        "string",
                                        "null"
                                      ]
                                    },
                                    "poll_millis": {
                                      "type": "integer",
                                      "format": "uint64",
                                      "minimum": 0,
                                      "default": 1000
                                    }
                                  },
                                  "additionalProperties": false,
                                  "required": [
                                    "version",
                                    "host"
                                  ]
                                }
                              ]
                            }
                          },
                          "additionalProperties": false,
                          "required": [
                            "enabled",
                            "configuration"
                          ]
                        }
                      },
                      "additionalProperties": false,
                      "required": [
                        "admitted"
                      ]
                    }
                  },
                  "required": [
                    "section",
                    "configuration"
                  ],
                  "additionalProperties": false
                }
              ]
            }
          },
          "additionalProperties": false,
          "required": [
            "version",
            "expected_revision",
            "update"
          ]
        }
      }
    }
  }
}
```

