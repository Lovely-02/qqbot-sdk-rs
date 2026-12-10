def invalid_input(error: ValueError | TypeError) -> ValueError | TypeError:
    setattr(error, "kind", "invalid_input")
    return error
