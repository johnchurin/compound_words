## Chicktionary
### Objective
Find words using letters of a seed word. For example: Seed word `ordinary` might elicit `ray` 
but `or` is too short. 
### Rules
* Words must be valid scrabble words 
* no proper names
* must have more than two letters
### Play
Each guessed word is entered until time is up. Then the words that are valid but 
were not guessed are displayed.
### API
<details>
<summary><code>POST</code> <code>/start/{word}</code> <b>Start a new game</b></summary> 

##### Parameters

> | name      |  type     | data type               | description                                                           |
> |-----------|-----------|-------------------------|-----------------------------------------------------------------------|
> | word      |  required | String                  | The seed word for this game                                           |

##### Responses

> | http code     | content-type                      | response                                                            |
> |---------------|-----------------------------------|---------------------------------------------------------------------|
> | `201`         | `text/plain;charset=UTF-8`        | `Id of new Game`                                                    |
> | `502`         | `text/html;charset=utf-8`         | Not a scrabble word                                                 |
</details>
<details>
<summary><code>GET</code> <code>/summary/{game}</code> <b>Get game summary</b></summary> 

##### Parameters

> | name      |  type     | data type               | description                                                           |
> |-----------|-----------|-------------------------|-----------------------------------------------------------------------|
> | game      |  required | String                  | Id of the game                                                        |

##### Responses

> | http code     | content-type                 | response                                                               |
> |---------------|------------------------------|------------------------------------------------------------------------|
> | `201`         | `application/json`           | `{"game": game-id, "guessed-count": integer, "total-count": integer }` |
> | `501`         | `text/html;charset=utf-8`    | Invalid game-id                                                        |
</details>
<details>
<summary><code>GET</code> <code>/games</code> <b>Return list of games</b></summary> 

##### Responses

> | http code     | content-type                      | response                                                            |
> |---------------|-----------------------------------|---------------------------------------------------------------------|
> | `201`         | `application/json`                | `[{"game": game-id, "seed": string}]`                               |
</details>
<details>
<summary><code>POST</code> <code>/add/{game}/{word}</code> <b>Add a word to a game</b></summary> 

##### Parameters

> | name      |  type     | data type               | description                                                           |
> |-----------|-----------|-------------------------|-----------------------------------------------------------------------|
> | game      |  required | String                  | Id of the game                                                        |
> | word      |  required | String                  | Word to be added                                                      |

##### Responses

> | http code     | content-type                      | response                                                            |
> |---------------|-----------------------------------|---------------------------------------------------------------------|
> | `200`         | None                              | (Success)                                                           |
> | `501`         | `text/html;charset=utf-8`         | Invalid game-id                                                     |
> | `502`         | `text/html;charset=utf-8`         | Not a scrabble word                                                 |
> | `503`         | `text/html;charset=utf-8`         | Word must be more tham two letters                                  |
> | `504`         | `text/html;charset=utf-8`         | Word must contain only letters                                      |
> | `504`         | `text/html;charset=utf-8`         | Duplicate word                                                      |
</details>
<details>
<summary><code>GET</code> <code>/words/{game}</code> <b>Get list of words guessed so far</b></summary> 

##### Parameters

> | name      |  type     | data type               | description                                                           |
> |-----------|-----------|-------------------------|-----------------------------------------------------------------------|
> | game      |  required | String                  | Id of the game                                                        |

##### Responses

> | http code     | content-type                      | response                                                            |
> |---------------|-----------------------------------|---------------------------------------------------------------------|
> | `201`         | `application/json`                | `{"game": game-id, [{"word": string, "description": string}] }`     |
> | `501`         | `text/html;charset=utf-8`         | Invalid game-id                                                     |
</details>

<details>
<summary><code>GET</code> <code>/missed/{game}</code> <b>Get list of missed words</b></summary> 

##### Parameters

> | name      |  type     | data type               | description                                                           |
> |-----------|-----------|-------------------------|-----------------------------------------------------------------------|
> | game      |  required | String                  | Id of the game                                                        |

##### Responses

> | http code     | content-type                      | response                                                            |
> |---------------|-----------------------------------|---------------------------------------------------------------------|
> | `201`         | `application/json`        | `{"game": game-id, [{"word": string, "description": string}] }`             |
> | `501`         | `text/html;charset=utf-8`         | Invalid game-id                                                     |
</details>
