use crate::support::*;
use rustmage as _;
use rustmage_core::{CardName, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..36 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("WAR scenario did not reach its expected continuation");
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn walker(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

#[test]
fn planewide_celebration_supports_all_four_occurrences_and_independent_repeated_targets() {
    let mut game = scenario(P);
    let permanent = put(&mut game, P, "Forest", Zone::Graveyard);
    let card = put(&mut game, P, "Planewide Celebration", Zone::Hand);
    let mut growing = game.clone();
    let Effect::Modal(modes) = Card::from_name("Planewide Celebration").unwrap().effect() else {
        panic!("Planewide Celebration needs its finite set of legal mode combinations");
    };
    assert_eq!(modes.len(), 35);
    let mode = modes
        .iter()
        .position(|mode| {
            mode.text
                == "Create a Citizen, Return a permanent card, Return a permanent card, Gain 4 life"
        })
        .unwrap() as u16;
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseMode { mode });
    for _ in 0..2 {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(permanent),
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(token, "Citizen"));
    assert_eq!(game.object_view(token).colors, 31);
    assert_eq!(stats(&game, token), (2, 2));
    assert_eq!(game.object_view(permanent).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].life, 24);

    let creature = put(&mut growing, P, "Bear Cub", Zone::Battlefield);
    growing.add_counter(creature, CounterKind::PlusOne, 1);
    let object = growing.object_ref(creature);
    let mode = modes
        .iter()
        .position(|mode| mode.text == "Create a Citizen, Proliferate, Proliferate, Gain 4 life")
        .unwrap() as u16;
    act(&mut growing, Action::AnnounceCast { card });
    act(&mut growing, Action::ChooseMode { mode });
    pay(&mut growing);
    pair(&mut growing);
    for expected in [2, 3] {
        act(&mut growing, Action::ProliferatePermanent { object });
        act(&mut growing, Action::FinishProliferate);
        assert_eq!(
            growing.counter_count(creature, CounterKind::PlusOne),
            expected
        );
    }
    settle(&mut growing);
    assert_eq!(growing.state.players[P.index()].life, 24);
}

#[test]
fn saheeli_makes_a_servo_then_copies_a_distinct_creature_as_an_additional_artifact() {
    let mut game = scenario(P);
    let saheeli = walker(&mut game, "Saheeli, Sublime Artificer");
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let grow = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, grow, Some(Target::Card(creature)));
    settle(&mut game);
    let servo = game.controlled_token_ids(P).next().unwrap();
    assert!(game.has_subtype(servo, "Servo"));
    assert_eq!(stats(&game, servo), (1, 1));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: saheeli,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let same = Action::ChooseTarget {
        target: Target::Card(servo),
    };
    act(&mut game, same.clone());
    reject(&mut game, same);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    let copy = game.object_view(servo);
    assert!(copy.is_token());
    assert_eq!(copy.name(), "Grizzly Bears");
    assert_eq!(copy.kinds & (1 | 16), 1 | 16);
    assert_eq!(stats(&game, servo), (2, 2));
    game.finish_cleanup();
    assert!(game.has_subtype(servo, "Servo"));
}

#[test]
fn sorin_gains_lifelink_damage_and_returns_an_exact_mana_value_vampire() {
    let mut game = scenario(P);
    let sorin = walker(&mut game, "Sorin, Vengeful Bloodlord");
    let grave = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    assert!(game.keywords(sorin).contains(Keywords::LIFELINK));
    let mut life = game.clone();
    activate(&mut life, sorin, 0, &[Target::Player(Q)]);
    settle(&mut life);
    assert_eq!(life.state.players[P.index()].life, 21);
    assert_eq!(life.state.players[Q.index()].life, 19);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: sorin,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(grave),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(sorin, CounterKind::Loyalty), 2);
    assert!(game.on_battlefield(grave) && game.has_subtype(grave, "Vampire"));
    assert!(game.keywords(grave).contains(Keywords::LIFELINK));
}

#[test]
fn storrev_returns_an_older_graveyard_card_and_excludes_that_combats_arrival() {
    let mut game = scenario(P);
    let storrev = put(&mut game, P, "Storrev, Devkarin Lich", Zone::Battlefield);
    let earlier = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let recent = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: storrev });
    act(&mut game, Action::FinishAttackers);
    game.move_object(recent, Zone::Graveyard);
    advance_until(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recent),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(earlier),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(earlier).zone, Zone::Hand);
    assert_eq!(game.object_view(recent).zone, Zone::Graveyard);
}

#[test]
fn tamiyo_finds_all_public_named_matches_recovers_a_card_and_prevents_opposing_discards() {
    let mut game = scenario(P);
    let tamiyo = walker(&mut game, "Tamiyo, Collector of Tales");
    let saved = put(&mut game, P, "Shock", Zone::Graveyard);
    let one = put(&mut game, P, "Bear Cub", Zone::Library);
    let other = put(&mut game, P, "Mountain", Zone::Library);
    let two = put(&mut game, P, "Bear Cub", Zone::Library);
    let mut recovered = game.clone();
    activate(&mut recovered, tamiyo, 1, &[Target::Card(saved)]);
    settle(&mut recovered);
    assert_eq!(recovered.object_view(saved).zone, Zone::Hand);
    activate(&mut game, tamiyo, 0, &[]);
    pair(&mut game);
    let value = EntryChoiceValue::CardName(CardName::from_name("Bear Cub").unwrap());
    act(&mut game, Action::ChooseEntryValue { value });
    settle(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Hand);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(one)));

    game.state.active = Q;
    game.state.priority = Q;
    let discard = put(&mut game, Q, "Mind Rot", Zone::Hand);
    cast(&mut game, discard, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Hand);
}

#[test]
fn teferi_restricts_opposing_timing_grants_sorcery_flash_and_can_return_then_draw() {
    let mut game = scenario(P);
    let teferi = walker(&mut game, "Teferi, Time Raveler");
    let instant = put(&mut game, Q, "Shock", Zone::Hand);
    let sorcery = put(&mut game, P, "Divination", Zone::Hand);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let mut bounce = game.clone();
    activate(&mut bounce, teferi, 1, &[Target::Card(theirs)]);
    settle(&mut bounce);
    assert_eq!(bounce.object_view(theirs).zone, Zone::Hand);
    assert_eq!(bounce.state.players[P.index()].cards_drawn_this_turn, 1);

    activate(&mut game, teferi, 0, &[]);
    settle(&mut game);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: sorcery })
    );
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: instant });
}

#[test]
fn tezzeret_reduces_creatures_and_uses_artifacts_for_damage_recovery_and_exact_entries() {
    let mut game = scenario(P);
    let tezzeret = walker(&mut game, "Tezzeret, Master of the Bridge");
    for name in ["Mazemind Tome", "Gingerbrute"] {
        put(&mut game, P, name, Zone::Battlefield);
    }
    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    let returnable = put(&mut game, P, "Steel Overseer", Zone::Graveyard);
    let mut recovered = game.clone();
    activate(&mut recovered, tezzeret, 1, &[Target::Card(returnable)]);
    settle(&mut recovered);
    assert_eq!(recovered.object_view(returnable).zone, Zone::Hand);
    let mut ultimate = game.clone();
    ultimate.add_counter(tezzeret, CounterKind::Loyalty, 3);
    let artifact = put(&mut ultimate, P, "Treasure Vault", Zone::Library);
    let unrelated = put(&mut ultimate, P, "Gingerbrute", Zone::Exile);
    let ordinary = put(&mut ultimate, P, "Hill Giant", Zone::Library);
    activate(&mut ultimate, tezzeret, 2, &[]);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(ultimate.object_view(unrelated).zone, Zone::Exile);
    assert_eq!(ultimate.object_view(ordinary).zone, Zone::Exile);
    game.clear_step_mana(false, false);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: creature })
    );
    activate(&mut game, tezzeret, 0, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn time_wipe_returns_the_exact_untargeted_choice_and_destroys_the_remaining_creatures() {
    let mut game = scenario(P);
    let kept = put(&mut game, P, "Wardscale Crocodile", Zone::Battlefield);
    let ours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Time Wipe", Zone::Hand);
    cast(&mut game, spell, None);
    pair(&mut game);
    let wrong = game.object_ref(theirs);
    reject(&mut game, Action::ChooseEffectObject { object: wrong });
    let object = game.object_ref(kept);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn tolsimir_creates_voja_and_uses_the_new_wolf_as_the_fight_participant() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Tolsimir, Friend to Wolves", Zone::Hand);
    let target = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut game, source, None);
    advance_until(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    let voja = game.controlled_token_ids(P).next().unwrap();
    let token = game.object_view(voja);
    assert_eq!(token.name(), "Voja, Friend to Elves");
    assert_eq!(stats(&game, voja), (3, 3));
    assert!(token.is_legendary() && token.has_subtype("Wolf"));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.object_view(voja).damage, 2);
    assert_eq!(game.object_view(source).damage, 0);
}
