use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RED: Mana = [0, 0, 0, 1, 0, 0];
const LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(RED)),
            Instruction::DamagePlayers(PlayerSet::Controller, 1),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const TRIPLE: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(3);
const MULTIPLIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TRIPLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[TRIPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: RED,
    }
}

#[test]
fn self_damage_waits_for_priority_and_tracks_the_source_through_rollback() {
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].life = 1;
    game.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let action = mana(source);
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.state.players[p.index()].life, 0);
    assert_eq!(game.state.players[p.index()].mana, RED);
    assert!(game.state.objects[source as usize].dealt_damage_this_incarnation);
    assert!(game.state.outcome.is_none());
    assert!(game.state.stack.is_empty());
    let mut paid = game.clone();
    pay(&mut paid);
    assert!(paid.state.outcome.is_some());

    game.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseManaRollback { keep });
        assert_eq!(
            branch.state.players[p.index()].life,
            if keep { 0 } else { 1 }
        );
        assert_eq!(branch.state.objects[source as usize].tapped, keep);
        assert_eq!(
            branch.state.objects[source as usize].dealt_damage_this_incarnation,
            keep
        );
    }
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.state.players[p.index()].life, 1);
    assert!(!indexed.state.objects[source as usize].tapped);
}

#[test]
fn mana_damage_obeys_lifelink_and_damage_multipliers() {
    let multiplier = Card::from_name("Candy Trail").unwrap();
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (multiplier, &MULTIPLIER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    game.state.objects[source as usize].gained_keywords = Keywords::LIFELINK;
    spawn(&mut game, p, multiplier, Zone::Battlefield);
    act(&mut game, mana(source));
    let player = &game.state.players[p.index()];
    assert_eq!(player.life, 20);
    assert_eq!(player.life_lost_this_turn, 3);
    assert_eq!(player.life_gained_this_turn, 3);
    assert!(game.state.stack.is_empty());
}

const PAID: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        exhaust: false,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: RED,
            life: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const PROTECTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PlayerProtectionUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn projected_funding_preserves_life_needed_for_the_enclosing_activation() {
    let land = Card::from_name("Hidden Cataract").unwrap();
    let fee = Card::from_name("Short Bow").unwrap();
    let shield = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (fee, &PAID), (shield, &PROTECTION)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let paid = spawn(&mut game, p, fee, Zone::Battlefield);
    let shield = spawn(&mut game, p, shield, Zone::Hand);
    let mut protected = game.clone();
    cast(&mut protected, shield, None);
    settle(&mut protected);
    let announce = Action::AnnounceActivate {
        card: paid,
        ability: 0,
        counter_payment: Counters::default(),
    };
    for g in [&mut game, &mut protected] {
        g.state.players[p.index()].life = 2;
        g.state.players[p.index()].mana = [0; 6];
    }
    reject(&mut game, announce.clone());
    act(&mut protected, announce);
    act(&mut protected, mana(source));
    assert_eq!(protected.state.players[p.index()].life, 2);
    assert!(!protected.state.objects[source as usize].dealt_damage_this_incarnation);
    pay(&mut protected);
    assert_eq!(protected.state.players[p.index()].life, 0);
}

#[test]
fn selective_rollback_keeps_actual_damage_when_a_multiplier_sacrifice_is_reversed() {
    const SAC_MANA: Mana = [0, 0, 0, 0, 0, 1];
    const SAC_MULTIPLIER: CardRules = CardRules {
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            exhaust: false,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed(SAC_MANA))],
            sorcery: false,
            once_per_turn: false,
        }],
        ..MULTIPLIER
    };
    let land = Card::from_name("Hidden Cataract").unwrap();
    let artifact = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(land, &LAND), (artifact, &SAC_MULTIPLIER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let multiplier = spawn(&mut game, p, artifact, Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut game,
        Action::ActivateMana {
            card: multiplier,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: SAC_MANA,
        },
    );
    act(&mut game, mana(source));
    assert_eq!(game.state.players[p.index()].life, 19);
    game.finish_cast_rollback(false);
    act(&mut game, Action::ChooseManaRollback { keep: false });
    act(&mut game, Action::ChooseManaRollback { keep: true });
    assert_eq!(game.object_view(multiplier).zone, Zone::Battlefield);
    assert_eq!(game.state.players[p.index()].mana, RED);
    assert_eq!(game.state.players[p.index()].life, 19);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
}
