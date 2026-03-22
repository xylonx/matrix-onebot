-- Add migration script here

CREATE TABLE "user" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP NOT NULL,
    "updated_at" TIMESTAMP NOT NULL,
    "deleted_at" TIMESTAMP,
    "mx_user_id" TEXT NOT NULL,
    "onebot_user_id" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_mx_user_id" ON "user" ("mx_user_id");
CREATE UNIQUE INDEX "idx_onebot_user_id" ON "user" ("onebot_user_id");

CREATE TABLE "room" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP NOT NULL,
    "updated_at" TIMESTAMP NOT NULL,
    "deleted_at" TIMESTAMP,
    "mx_room_id" TEXT NOT NULL,
    "onebot_room_id" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_mx_room_id" ON "room" ("mx_room_id");
CREATE UNIQUE INDEX "idx_onebot_room_id" ON "room" ("onebot_room_id");

CREATE TABLE "transaction" (
    "id" BIGSERIAL PRIMARY KEY,
    "created_at" TIMESTAMP NOT NULL,
    "updated_at" TIMESTAMP NOT NULL,
    "deleted_at" TIMESTAMP,
    "mx_txn_id" TEXT NOT NULL,
    "onebot_message_id" TEXT NOT NULL
);

CREATE UNIQUE INDEX "idx_mx_txn_id" ON "transaction" ("mx_txn_id");
CREATE UNIQUE INDEX "idx_onebot_message_id" ON "transaction" (
    "onebot_message_id"
);
