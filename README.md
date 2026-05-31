
Finance Calculator API

Endpoints:
GET /

POST /simple-interest
{
  "principal":1000,
  "rate_percent":10,
  "time_years":2
}

POST /compound-interest
{
  "principal":1000,
  "rate_percent":10,
  "years":5,
  "compounds_per_year":12
}

POST /loan-payment
{
  "principal":100000,
  "annual_rate_percent":12,
  "months":360
}
