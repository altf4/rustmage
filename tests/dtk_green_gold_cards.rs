use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn counters(game: &Game, card: CardId) -> u64 {
    game.counter_count(card, CounterKind::PlusOne)
}

fn morph(game: &mut Game, name: &str, generic: u32) -> ObjectRef {
    game.state.players[P.index()].mana = [8; 6];
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceMorph { card });
    act(
        game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, generic],
        },
    );
    settle(game);
    let object = game.object_ref(card);
    assert!(game.is_face_down(object), "{name}");
    assert_eq!(stats(game, card), (2, 2), "{name}");
    object
}

fn megamorph(game: &mut Game, object: ObjectRef, generic: u32, greens: u32) {
    game.state.players[P.index()].mana = [8; 6];
    let mut cost = ManaCost::with_symbols(generic, &[]);
    cost.colored[4] = greens;
    act(game, Action::BeginMorphFaceUp { object, cost });
    act(
        game,
        Action::PayFaceUp {
            payment: [0, 0, 0, 0, greens, generic],
        },
    );
    assert_eq!(game.object_ref(object.card), object);
    assert!(!game.is_face_down(object));
}

#[test]
fn green_megamorph_cards_reveal_their_own_exact_results() {
    let mut game = scenario(P);
    let raptor = put(&mut game, P, "Deathmist Raptor", Zone::Graveyard);
    let other_raptor = put(&mut game, Q, "Deathmist Raptor", Zone::Graveyard);
    let witness = morph(&mut game, "Segmented Krotiq", 3);
    megamorph(&mut game, witness, 6, 1);
    assert_eq!(stats(&game, witness.card), (7, 6));
    assert_eq!(counters(&game, witness.card), 1);
    passes(&mut game);
    let saved = game.clone();
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(raptor).zone, Zone::Graveyard);
    for face_down in [false, true] {
        let mut fork = saved.clone();
        act(&mut fork, Action::ChooseGraveyardSourceReturn { face_down });
        let result = fork.object_view(raptor);
        assert_eq!(result.zone, Zone::Battlefield);
        assert_eq!(fork.is_face_down(result.reference), face_down);
        assert_eq!(counters(&fork, raptor), 0);
        assert_eq!(result.keywords.contains(Keywords::DEATHTOUCH), !face_down);
        assert_eq!(fork.object_view(other_raptor).zone, Zone::Graveyard);
        if face_down {
            megamorph(&mut fork, result.reference, 4, 1);
            assert_eq!(stats(&fork, raptor), (4, 4));
        }
    }

    let mut game = scenario(P);
    let ambushers = put(&mut game, P, "Salt Road Ambushers", Zone::Battlefield);
    let forest = put(&mut game, P, "Forest", Zone::Graveyard);
    let wrong = put(&mut game, Q, "Forest", Zone::Graveyard);
    let den = morph(&mut game, "Den Protector", 3);
    megamorph(&mut game, den, 1, 1);
    let target = Action::ChooseTarget {
        target: Target::Card(forest),
    };
    let wrong_target = Action::ChooseTarget {
        target: Target::Card(wrong),
    };
    for _ in 0..3 {
        if game.legal_actions().contains(&target) {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    reject(&mut game, wrong_target);
    act(&mut game, target);
    settle(&mut game);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert_eq!(game.object_view(wrong).zone, Zone::Graveyard);
    assert_eq!(stats(&game, den.card), (5, 4));
    assert_eq!(counters(&game, ambushers), 0);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let equal = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.set_counters(equal, Counters::of(CounterKind::PlusOne, 3));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.objects[den.card as usize].summoning_sick = false;
    act(&mut game, Action::Attack { card: den.card });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: den.card,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: equal,
            attacker: den.card,
        },
    );
}

#[test]
fn shield_bearer_and_herdchaser_distinguish_other_creature_recipients() {
    let mut game = scenario(P);
    let own_dragon = put(&mut game, P, "Herdchaser Dragon", Zone::Battlefield);
    let enemy_dragon = put(&mut game, Q, "Herdchaser Dragon", Zone::Battlefield);
    let guard = morph(&mut game, "Guardian Shield-Bearer", 3);
    megamorph(&mut game, guard, 3, 1);
    for invalid in [guard.card, enemy_dragon] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own_dragon),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, guard.card), (3, 2));
    assert_eq!(counters(&game, own_dragon), 1);
    let herdchaser = morph(&mut game, "Herdchaser Dragon", 3);
    megamorph(&mut game, herdchaser, 5, 2);
    settle(&mut game);
    let dragon = game.object_view(herdchaser.card);
    assert_eq!(stats(&game, herdchaser.card), (4, 4));
    assert!(
        dragon
            .keywords
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    assert_eq!(counters(&game, own_dragon), 2);
    assert_eq!(counters(&game, enemy_dragon), 0);
    assert_eq!(counters(&game, guard.card), 1);
}

#[test]
fn obscuring_aether_is_a_face_down_discount_until_its_own_turn_down() {
    let mut game = scenario(P);
    let aether = put(&mut game, P, "Obscuring Aether", Zone::Battlefield);
    let source = game.object_ref(aether);
    let _ = morph(&mut game, "Segmented Krotiq", 2);
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, .. } | Action::AnnounceActivate { card, .. } if *card == aether),
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_ref(aether), source);
    assert_eq!(stats(&game, aether), (2, 2));
    assert!(game.is_face_down(source));
    let witness = put(&mut game, P, "Segmented Krotiq", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceMorph { card: witness });
    game.state.players[P.index()].mana[5] = 3;
    act(&mut game, Action::AnnounceMorph { card: witness });
}

#[test]
fn scaleguard_receives_one_entry_counter_for_either_dragon_witness() {
    for (controlled, reveal) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut game = scenario(P);
        if controlled {
            put(&mut game, P, "Herdchaser Dragon", Zone::Battlefield);
        }
        let dragon = put(&mut game, P, "Herdchaser Dragon", Zone::Hand);
        let sentinel = put(&mut game, P, "Scaleguard Sentinels", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: sentinel });
        act(&mut game, Action::ChooseCastBehold { pay: reveal });
        pay(&mut game);
        if reveal {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
            let object = game.object_ref(dragon);
            assert!(!game.observe(Q).known_hand.contains(&object));
            act(&mut game, Action::ChooseBeholdCost { object });
            assert!(game.observe(Q).known_hand.contains(&object));
        }
        settle(&mut game);
        assert_eq!(counters(&game, sentinel), u64::from(controlled || reveal));
    }
}
