ALTER TABLE media
ADD date_added DATE NOT NULL DEFAULT 0;

UPDATE media
SET date_added = current_date;
