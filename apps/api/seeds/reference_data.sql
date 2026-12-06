INSERT INTO locations (state, city, is_active) VALUES
  ('Maharashtra', 'Mumbai', true),
  ('Maharashtra', 'Navi Mumbai', true),
  ('Maharashtra', 'Thane', false),
  ('Maharashtra', 'Pune', false)
ON CONFLICT (state, city) DO NOTHING;

INSERT INTO industries (name) VALUES
  ('Food and Beverage'), ('Education'), ('Technology'), ('Retail'),
  ('Finance'), ('Health and Wellness'), ('Media and Entertainment'), ('Automotive')
ON CONFLICT (name) DO NOTHING;

INSERT INTO event_categories (name) VALUES
  ('Technical'), ('Cultural'), ('Sports'), ('Business'), ('Social')
ON CONFLICT (name) DO NOTHING;
