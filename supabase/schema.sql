BEGIN;

CREATE TABLE public.profiles (
    id uuid PRIMARY KEY REFERENCES auth.users(id) ON DELETE CASCADE,
    username text NOT NULL DEFAULT '',
    avatar_url text,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE public.jobs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    title text NOT NULL,
    company text,
    description text NOT NULL,
    category text NOT NULL,
    keywords text,
    salary text,
    people text,
    contact text,
    address text,
    city text,
    state text NOT NULL,
    zip text,
    latitude double precision NOT NULL CHECK (latitude BETWEEN -90 AND 90),
    longitude double precision NOT NULL CHECK (longitude BETWEEN -180 AND 180),
    status text NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL DEFAULT (now() + interval '7 days')
);

CREATE TABLE public.life_posts (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    title text NOT NULL,
    body text NOT NULL,
    category text NOT NULL,
    keywords text,
    price text,
    contact text,
    address text,
    city text,
    state text NOT NULL,
    zip text,
    latitude double precision CHECK (latitude BETWEEN -90 AND 90),
    longitude double precision CHECK (longitude BETWEEN -180 AND 180),
    status text NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL DEFAULT (now() + interval '7 days'),
    CHECK ((latitude IS NULL) = (longitude IS NULL))
);

CREATE TABLE public.favorites (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    job_id uuid REFERENCES public.jobs(id) ON DELETE CASCADE,
    life_post_id uuid REFERENCES public.life_posts(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(job_id, life_post_id) = 1),
    UNIQUE (user_id, job_id),
    UNIQUE (user_id, life_post_id)
);

CREATE INDEX jobs_state_idx ON public.jobs(state);
CREATE INDEX jobs_location_idx ON public.jobs(latitude, longitude);
CREATE INDEX jobs_expires_idx ON public.jobs(expires_at);
CREATE INDEX life_state_idx ON public.life_posts(state);
CREATE INDEX life_location_idx ON public.life_posts(latitude, longitude);
CREATE INDEX life_expires_idx ON public.life_posts(expires_at);

ALTER TABLE public.profiles ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.jobs ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.life_posts ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.favorites ENABLE ROW LEVEL SECURITY;

REVOKE ALL ON public.profiles, public.jobs,
    public.life_posts, public.favorites FROM anon, authenticated;
GRANT SELECT ON public.jobs, public.life_posts TO anon;
GRANT SELECT, INSERT, UPDATE, DELETE
ON public.profiles, public.jobs,
   public.life_posts, public.favorites
TO authenticated;

CREATE POLICY profiles_owner ON public.profiles
FOR ALL TO authenticated
USING (auth.uid() = id)
WITH CHECK (auth.uid() = id);

CREATE POLICY jobs_public_read ON public.jobs
FOR SELECT TO anon, authenticated
USING (status = 'active' AND expires_at > now());

CREATE POLICY jobs_owner ON public.jobs
FOR ALL TO authenticated
USING (auth.uid() = user_id)
WITH CHECK (auth.uid() = user_id);

CREATE POLICY life_public_read ON public.life_posts
FOR SELECT TO anon, authenticated
USING (status = 'active' AND expires_at > now());

CREATE POLICY life_owner ON public.life_posts
FOR ALL TO authenticated
USING (auth.uid() = user_id)
WITH CHECK (auth.uid() = user_id);

CREATE POLICY favorites_owner ON public.favorites
FOR ALL TO authenticated
USING (auth.uid() = user_id)
WITH CHECK (auth.uid() = user_id);

COMMIT;
