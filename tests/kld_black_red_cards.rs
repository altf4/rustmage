//! Played scenarios for Kaladesh's black and red definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
const SERVO: Card = Card::from_catalogue_id(5487);

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn add_energy(game: &mut Game, player: Player, amount: u64) {
    game.state.players[player.index()].add_player_counter(ENERGY, amount);
}

fn put_cast(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn announced_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    if let Some(direct) = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::Activate { card: id, ability: index, target: bound, .. }
            if *id == card && *index == ability && *bound == target)
    }) {
        act(game, direct);
        return;
    }
    act(game, announced_ability(card, ability));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn attack(game: &mut Game, attacker: CardId) {
    game.begin_step(Step::BeginCombat);
    passes(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn reject(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let before = game.snapshot();
    let revision = game.revision();
    assert_eq!(game.apply(actor, action), Err(Error::IllegalAction));
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
}

#[test]
fn exact_energy_spend_controls_the_two_removal_effects() {
    for (name, gained, is_damage) in [("Harnessed Lightning", 3, true), ("Die Young", 2, false)] {
        let mut game = scenario(P);
        add_energy(&mut game, P, 2);
        let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        put_cast(&mut game, P, name, Some(Target::Card(target)));
        passes(&mut game);
        assert_eq!(energy(&game, P), 2 + gained, "{name}");
        assert_eq!(
            game.observe(P).player_counter_choice.unwrap().maximum,
            2 + gained
        );
        assert!(game.observe(Q).player_counter_choice.is_none());
        reject(
            &mut game,
            Action::ChoosePlayerCounterAmount { amount: gained + 3 },
        );
        for paid in [0, 2] {
            let mut child = game.clone();
            act(
                &mut child,
                Action::ChoosePlayerCounterAmount { amount: paid },
            );
            assert_eq!(energy(&child, P), 2 + gained - paid, "{name}");
            let final_target = child.object_view(target);
            assert_eq!(
                final_target.damage,
                if is_damage { i128::from(paid) } else { 0 }
            );
            assert_eq!(
                final_target.toughness,
                if is_damage { 3 } else { 3 - i128::from(paid) }
            );
        }
    }
}

#[test]
fn thriving_attackers_gain_energy_then_choose_whether_to_grow() {
    for name in ["Thriving Grubs", "Thriving Rats"] {
        let mut game = scenario(P);
        let card = put_cast(&mut game, P, name, None);
        settle(&mut game);
        assert_eq!(energy(&game, P), 2, "{name}");
        game.state.objects[card as usize].summoning_sick = false;
        attack(&mut game, card);
        passes(&mut game);
        for accept in [true, false] {
            let mut child = game.clone();
            act(&mut child, Action::ChooseOptional { accept });
            assert_eq!(energy(&child, P), if accept { 0 } else { 2 }, "{name}");
            assert_eq!(
                child.counter_count(card, CounterKind::PlusOne),
                u64::from(accept),
                "{name}"
            );
        }
    }
}

#[test]
fn energy_activated_creatures_pay_exact_costs_and_only_the_renegade_taps() {
    let mut game = scenario(P);
    let renegade = put_cast(&mut game, P, "Aethertorch Renegade", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 4);
    game.state.objects[renegade as usize].summoning_sick = false;
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut game, announced_ability(renegade, 1));
    activate(&mut game, renegade, 0, Some(Target::Card(victim)));
    assert!(game.object_view(renegade).tapped);
    assert_eq!(energy(&game, P), 2);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
    game.state.objects[renegade as usize].tapped = false;
    add_energy(&mut game, P, 6);
    activate(&mut game, renegade, 1, Some(Target::Player(Q)));
    settle(&mut game);
    assert!(game.object_view(renegade).tapped);
    assert_eq!(energy(&game, P), 0);
    assert_eq!(game.state.players[Q.index()].life, 14);

    let artist = put_cast(&mut game, P, "Spontaneous Artist", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 1);
    game.state.objects[artist as usize].tapped = true;
    game.state.players[P.index()].mana = [0; 6];
    activate(&mut game, artist, 0, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(energy(&game, P), 0);
    assert!(game.object_view(victim).keywords.contains(Keywords::HASTE));
}

#[test]
fn energy_spell_rewards_the_gorger_once_per_gain_and_preserves_other_effects() {
    let mut game = scenario(P);
    let gorger = put_cast(&mut game, P, "Territorial Gorger", None);
    settle(&mut game);
    assert!(
        game.object_view(gorger)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    let hand_before = game.observe(P).players[P.index()].hand_count;
    put_cast(&mut game, P, "Live Fast", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(energy(&game, P), 2);
    assert_eq!(
        game.observe(P).players[P.index()].hand_count,
        hand_before + 2
    );
    let row = game.object_view(gorger);
    assert_eq!((row.power, row.toughness), (4, 4));
    assert_eq!(row.counters.plus_one, 0);
}

#[test]
fn hellion_end_step_payment_keeps_exact_source_and_declining_sacrifices_it() {
    let mut game = scenario(P);
    let hellion = put_cast(&mut game, P, "Lathnu Hellion", None);
    settle(&mut game);
    assert!(game.object_view(hellion).keywords.contains(Keywords::HASTE));
    assert_eq!(energy(&game, P), 2);
    game.begin_step(Step::End);
    passes(&mut game);
    for accept in [true, false] {
        let mut child = game.clone();
        act(&mut child, Action::ChooseOptional { accept });
        assert_eq!(energy(&child, P), if accept { 0 } else { 2 });
        assert_eq!(
            child.object_view(hellion).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn doorbuster_binds_its_blocker_before_the_energy_decision() {
    let mut game = scenario(P);
    let attacker = put_cast(&mut game, P, "Maulfist Doorbuster", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    game.state.objects[attacker as usize].summoning_sick = false;
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut game, attacker);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    passes(&mut game);
    for accept in [true, false] {
        let mut child = game.clone();
        act(&mut child, Action::ChooseOptional { accept });
        assert_eq!(energy(&child, P), if accept { 1 } else { 2 });
        assert_eq!(
            child
                .object_view(blocker)
                .keywords
                .contains(Keywords::CANT_BLOCK),
            accept
        );
    }
}
