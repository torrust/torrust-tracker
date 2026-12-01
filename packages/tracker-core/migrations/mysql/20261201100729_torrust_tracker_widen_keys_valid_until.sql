-- Widen keys.valid_until from signed 32-bit INT to BIGINT so an expiry after
-- 2038-01-19 03:14:07 UTC can be stored (issue 3093). The column stays nullable
-- (NULL means a permanent key) and existing values are kept.
ALTER TABLE `keys` MODIFY `valid_until` BIGINT;
