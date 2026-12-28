- Saving a new meeting again after the first Save got no answer (a
  timeout, a cut connection, a gateway's 502 or 504) no longer risks a
  second meeting: every Save of the form sends the same TransactionId, and
  when the service says the meeting was made already, OST finds it and
  sends it whatever was changed in the form since, or, where it can't look,
  says "This meeting may already have been scheduled. Check your calendar
  before you try again." Such a failure now says "We could not schedule
  this meeting. Please try again.", as Teams does.
