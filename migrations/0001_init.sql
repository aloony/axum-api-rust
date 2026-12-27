create table if not exists questions (
    id uuid primary key default gen_random_uuid(),
    title varchar(255) not null,
    description varchar(255) not null,
    created_at timestamp not null default current_timestamp
);

create table if not exists answers (
    id uuid primary key default gen_random_uuid(),
    question_id uuid not null references questions (
        id
    ) on delete cascade,
    content varchar(255) not null,
    created_at timestamp not null default current_timestamp
);
