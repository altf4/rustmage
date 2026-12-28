use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod choices;
mod combat;
mod reprints;

const P: Player = Player::P0;
const O: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn battlefield(game: &mut Game, name: &str) -> CardId {
    put(game, P, name, Zone::Battlefield)
}

fn hand(game: &mut Game, name: &str) -> CardId {
    put(game, P, name, Zone::Hand)
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn start_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    start_step(game, Step::BeginCombat);
    pass_pair(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn count_card(game: &Game, player: Player, card: Card) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|row| row.zone == Zone::Battlefield && row.controller == player && row.card == card)
        .count()
}

#[test]
fn ashes_of_the_abhorrent_stops_graveyard_actions_and_watches_both_players_creatures_die() {
    let mut game = scenario(P);
    let courier = put(&mut game, P, "Combat Courier", Zone::Graveyard);
    let flashback = put(&mut game, P, "Think Twice", Zone::Graveyard);
    let unearth = activation(courier, 1);
    let flashback = Action::AnnounceFlashback { card: flashback };
    assert!(game.legal_actions().contains(&unearth));
    assert!(game.legal_actions().contains(&flashback));
    let lock = battlefield(&mut game, "Ashes of the Abhorrent");
    reject(&mut game, unearth.clone());
    reject(&mut game, flashback.clone());
    for player in [P, O] {
        let victim = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.move_object(victim, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
    }
    assert_eq!(game.state.players[P.index()].life, 22);
    game.move_object(lock, Zone::Graveyard);
    assert!(game.legal_actions().contains(&unearth));
    assert!(game.legal_actions().contains(&flashback));
}

#[test]
fn axis_of_mortality_exchanges_two_distinct_players_only_if_its_controller_accepts() {
    let mut game = scenario(P);
    battlefield(&mut game, "Axis of Mortality");
    game.state.players[P.index()].life = 24;
    game.state.players[O.index()].life = 13;
    start_step(&mut game, Step::Upkeep);
    let own_life = Action::ChooseTarget {
        target: Target::Player(P),
    };
    act(&mut game, own_life.clone());
    reject(&mut game, own_life);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.players[P.index()].life, 24);
    assert_eq!(declined.state.players[O.index()].life, 13);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].life, 13);
    assert_eq!(game.state.players[O.index()].life, 24);
}

#[test]
fn adaptation_names_a_subtype_and_ruse_draws_only_for_a_pirate_it_exiles() {
    let mut game = scenario(P);
    let creature = battlefield(&mut game, "Grizzly Bears");
    let ruse = hand(&mut game, "Siren's Ruse");
    let mut without_adaptation = game.clone();
    cast(&mut without_adaptation, ruse, Some(Target::Card(creature)));
    settle(&mut without_adaptation);
    assert_eq!(
        without_adaptation.state.players[P.index()].cards_drawn_this_turn,
        0
    );

    let adaptation = hand(&mut game, "Arcane Adaptation");
    cast(&mut game, adaptation, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed("Pirate")),
        },
    );
    let opponent_creature = put(&mut game, O, "Sailor of Means", Zone::Battlefield);
    let before = game.object_ref(creature);
    act(&mut game, Action::AnnounceCast { card: ruse });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent_creature),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), before);
}

#[test]
fn kopala_taxes_an_opponents_targeting_of_its_own_merfolk() {
    let mut game = scenario(O);
    let kopala = battlefield(&mut game, "Kopala, Warden of Waves");
    let protected = battlefield(&mut game, "Universal Automaton");
    let other = battlefield(&mut game, "Grizzly Bears");
    let spell = put(&mut game, O, "Shock", Zone::Hand);
    game.state.players[O.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut game, Action::AnnounceCast { card: spell });
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(other)
    }));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(kopala),
        },
    );

    let mut game = scenario(O);
    battlefield(&mut game, "Kopala, Warden of Waves");
    let target = battlefield(&mut game, "Universal Automaton");
    let shock = put(&mut game, O, "Shock", Zone::Hand);
    game.state.players[O.index()].mana = [0, 0, 0, 1, 0, 2];
    cast(&mut game, shock, Some(Target::Card(target)));
    assert_eq!(game.state.players[O.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn mavren_uses_nontoken_vampire_attackers_and_herald_allows_only_counterless_blocks() {
    let mut game = scenario(P);
    battlefield(&mut game, "Mavren Fein, Dusk Apostle");
    let herald = battlefield(&mut game, "Herald of Secret Streams");
    let vampire = battlefield(&mut game, "Legion Conquistador");
    let token = Card::from_catalogue_id(5575);
    let token_attacker = spawn(&mut game, P, token, Zone::Battlefield);
    let blocker = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(vampire, CounterKind::PlusOne, 1);
    let mut only_token = game.clone();
    declare(&mut only_token, &[token_attacker]);
    assert!(only_token.state.stack.is_empty());

    declare(&mut game, &[vampire, token_attacker]);
    settle(&mut game);
    assert_eq!(count_card(&game, P, token), 2);
    pass_pair(&mut game);
    let prohibited = Action::Block {
        blocker,
        attacker: vampire,
    };
    reject(&mut game, prohibited.clone());
    assert!(game.legal_actions().contains(&Action::Block {
        blocker,
        attacker: token_attacker
    }));
    game.move_object(herald, Zone::Graveyard);
    assert!(game.legal_actions().contains(&prohibited));
}

#[test]
fn sanguine_sacrament_credits_announced_x_and_returns_to_its_owners_library_bottom() {
    let mut game = scenario(P);
    let sacrament = hand(&mut game, "Sanguine Sacrament");
    act(&mut game, Action::AnnounceCast { card: sacrament });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
    assert_eq!(game.state.players[P.index()].library[0], sacrament);
}

#[test]
fn stormtamer_counters_a_bound_spell_and_swindle_credits_that_spells_mana_value() {
    let mut game = scenario(O);
    let stormtamer = battlefield(&mut game, "Siren Stormtamer");
    let friend = battlefield(&mut game, "Grizzly Bears");
    let spell = put(&mut game, O, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(friend)));
    act(&mut game, Action::Pass);
    let mut swindle = game.clone();
    let counter = hand(&mut swindle, "Spell Swindle");
    cast(&mut swindle, counter, Some(Target::Spell(spell)));
    settle(&mut swindle);
    assert_eq!(swindle.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(swindle.object_view(friend).damage, 0);
    assert_eq!(count_card(&swindle, P, Card::from_catalogue_id(5302)), 1);
    let target = game.state.stack.last().unwrap().id;
    act(&mut game, activation(stormtamer, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(target),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(stormtamer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(friend).damage, 0);
}

#[test]
fn steadfast_armasaur_taps_while_attacking_and_hits_only_its_actual_blocker() {
    let mut game = scenario(P);
    let armasaur = battlefield(&mut game, "Steadfast Armasaur");
    let blocker = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    let bystander = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..2 {
        battlefield(&mut game, "Plains");
    }
    declare(&mut game, &[armasaur]);
    assert!(!game.object_view(armasaur).tapped);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: armasaur,
        },
    );
    act(&mut game, Action::FinishBlockers);
    choose(&mut game, |action| matches!(action, Action::TapMana { .. }));
    choose(&mut game, |action| matches!(action, Action::TapMana { .. }));
    act(&mut game, activation(armasaur, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bystander),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(armasaur).tapped);
    assert_eq!(game.object_view(blocker).damage, 3);
}

#[test]
fn cleric_entry_life_and_sunwing_tapping_follow_their_respective_live_providers() {
    let mut game = scenario(O);
    battlefield(&mut game, "Kinjalli's Sunwing");
    let cleric = put(&mut game, O, "Inspiring Cleric", Zone::Hand);
    cast(&mut game, cleric, None);
    settle(&mut game);
    assert!(game.object_view(cleric).tapped);
    assert_eq!(game.state.players[O.index()].life, 24);
    let guard = battlefield(&mut game, "Tocatli Honor Guard");
    let second = put(&mut game, O, "Inspiring Cleric", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    assert!(game.object_view(second).tapped);
    assert_eq!(game.state.players[O.index()].life, 24);
    game.move_object(guard, Zone::Graveyard);
    let third = put(&mut game, O, "Inspiring Cleric", Zone::Hand);
    cast(&mut game, third, None);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].life, 28);
}

#[test]
fn overflowing_insight_draws_seven_for_the_targeted_opponent() {
    let mut game = scenario(P);
    let insight = hand(&mut game, "Overflowing Insight");
    cast(&mut game, insight, Some(Target::Player(O)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[O.index()].cards_drawn_this_turn, 7);
}
