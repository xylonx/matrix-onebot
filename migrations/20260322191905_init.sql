-- Add migration script here

CREATE TABLE "puppet" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "updated_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "deleted_at" TIMESTAMP WITH TIME ZONE NULL,
    "mx_user_id" TEXT NOT NULL,
    "onebot_platform" TEXT NOT NULL,
    "onebot_user_id" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_mx_user_id" ON "puppet" ("mx_user_id");
CREATE UNIQUE INDEX "idx_onebot_user_id" ON "puppet" ("onebot_user_id");

CREATE TABLE "portal" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "updated_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "deleted_at" TIMESTAMP WITH TIME ZONE,
    "mx_room_id" TEXT NOT NULL,
    "mx_room_alias" TEXT NOT NULL,
    "onebot_platform" TEXT NOT NULL,
    "onebot_room_id" TEXT NOT NULL,
    "onebot_room_type" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_mx_room_id" ON "portal" ("mx_room_id");
CREATE UNIQUE INDEX "idx_onebot_room_id" ON "portal" ("onebot_room_id");

CREATE TABLE "transaction" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "updated_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "deleted_at" TIMESTAMP WITH TIME ZONE,
    "status" TEXT NOT NULL,
    "mx_txn_id" TEXT NOT NULL,
    "mx_txn_room_id" TEXT NOT NULL,
    "onebot_instance_id" UUID NOT NULL,
    "onebot_message_id" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_transaction_mx_txn_id" ON "transaction" ("mx_txn_id");
CREATE UNIQUE INDEX "idx_transaction_onebot_instance_id_message_id" ON "transaction" (
    "onebot_instance_id", "onebot_message_id"
);

CREATE TABLE "onebot_instance" (
    "id" UUID NOT NULL DEFAULT gen_random_uuid(),
    "created_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "updated_at" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    "deleted_at" TIMESTAMP WITH TIME ZONE,
    "protocol" TEXT NOT NULL,
    "platform" TEXT NOT NULL,
    "owner_id" TEXT NOT NULL,
    "endpoint" TEXT NOT NULL,
    "action_token" TEXT,
    "event_token" TEXT,
    CONSTRAINT onebot_instance_pkey PRIMARY KEY ("id")
);
