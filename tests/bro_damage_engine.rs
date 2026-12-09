use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const INCREASE: ReplacementSpec = ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus {
    colors: 8,
    kinds: 16,
    amount: 1,
};
const SHIELD: ReplacementSpec = ReplacementSpec::PreventDamageToOtherAttackingSubtype("Soldier");
const INCREASE_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[INCREASE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SHIELD_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SHIELD)],
    }],
    extras: &CardExtras {
        replacement_effects: &[SHIELD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FOG: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatDamageFromPowerAtMostThisTurn(3)],
    ),
    ..CardRules::EMPTY
};

fn packet(game: &mut Game, source: CardId, target: Target, combat: bool, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn matching_colors_or_types_raise_damage_only_to_opposing_recipients() {
    let candy = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(candy, &INCREASE_RULES)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = spawn(&mut game, p, candy, Zone::Battlefield);
    let red = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let green = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    packet(&mut game, artifact, Target::Player(p.other()), false, true);
    packet(&mut game, red, Target::Card(enemy), true, true);
    packet(&mut game, green, Target::Player(p.other()), true, true);
    packet(&mut game, red, Target::Player(p), false, true);
    packet(&mut game, enemy, Target::Player(p), true, true);
    assert_eq!(game.state.objects[enemy as usize].damage, 2);
    assert_eq!(game.state.players[p.index()].life, 18);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 14);
}

#[test]
fn only_other_attacking_soldiers_receive_the_live_prevention_effect() {
    let soldier = Card::from_name("Resolute Reinforcements").unwrap();
    let _rules = fixture_rules::activate(&[(soldier, &SHIELD_RULES)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, soldier, Zone::Battlefield);
    let attacker = put(&mut game, p, "Earth Kingdom Soldier", Zone::Battlefield);
    let other = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    packet(&mut game, enemy, Target::Card(attacker), false, true);
    assert_eq!(game.state.objects[attacker as usize].damage, 1);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for id in [source, attacker, other] {
        act(&mut game, Action::Attack { card: id });
    }
    act(&mut game, Action::FinishAttackers);
    packet(&mut game, enemy, Target::Card(attacker), false, true);
    assert_eq!(game.state.objects[attacker as usize].damage, 1);
    packet(&mut game, enemy, Target::Card(attacker), true, false);
    assert_eq!(game.state.objects[attacker as usize].damage, 2);
    for id in [source, other] {
        packet(&mut game, enemy, Target::Card(id), true, true);
        assert_eq!(game.state.objects[id as usize].damage, 1);
    }
}

#[test]
fn combat_damage_prevention_samples_source_power_at_damage_time() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FOG)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let fog = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, fog, None);
    settle(&mut game);
    packet(&mut game, attacker, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 20);
    packet(&mut game, attacker, Target::Player(p), false, true);
    packet(&mut game, attacker, Target::Player(p), true, false);
    game.state.objects[attacker as usize].counters.plus_one = 1;
    packet(&mut game, attacker, Target::Player(p), true, true);
    assert_eq!(game.state.players[p.index()].life, 17);
}

const RECEIPT_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRememberPlayersScaled(AmountValue::Fixed(2)),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
        ],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControllerDamageToEnchantedCreature;
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
        TargetRule::creature_you_control(),
    ))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn life_gain_uses_actual_damage_to_the_final_recipient_even_above_lethal() {
    let candy = Card::from_name("Candy Trail").unwrap();
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &RECEIPT_SPELL),
        (candy, &INCREASE_RULES),
        (aura, &AURA),
    ]);
    let p = Player::P0;
    for shield in [false, true] {
        let mut game = scenario(p);
        spawn(&mut game, p, candy, Zone::Battlefield);
        let recipient = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let redirect = spawn(&mut game, p.other(), aura, Zone::Battlefield);
        game.state.objects[redirect as usize].attached_to = Some(game.object_ref(recipient));
        if shield {
            game.add_counter(recipient, CounterKind::Shield, 1);
        }
        let spell = put(&mut game, p, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(p.other())));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        // Apply the red source's increase before redirecting the event.
        if matches!(game.state.pending, Pending::Replacement { .. }) {
            choose(
                &mut game,
                |action| matches!(action,Action::ChooseReplacement { source, .. } if source.card != redirect),
            );
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if shield { 20 } else { 23 }
        );
        assert_eq!(game.state.players[p.other().index()].life, 20);
        assert_eq!(
            game.object_view(recipient).zone,
            if shield {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.counter_count(recipient, CounterKind::Shield), 0);
    }
}

#[test]
fn group_counters_include_kindred_and_exclude_only_the_exact_source() {
    const GROUP: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutOtherPermanentGroupCounters {
                filters: &[BattlefieldFilter {
                    kinds: 0,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Goblin"),
                    max_mana: u32::MAX,
                }],
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        }],
        ..CardRules::EMPTY
    };
    let goblin = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &GROUP)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, goblin, Zone::Battlefield);
    let other = spawn(&mut game, p, goblin, Zone::Battlefield);
    let kindred = put(&mut game, p, "Boggart Mischief", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Boggart Mischief", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(game.object_view(kindred).kinds & 1, 0);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    for blinked in [false, true] {
        let mut branch = game.clone();
        if blinked {
            branch.move_object(source, Zone::Exile);
            branch.move_object(source, Zone::Battlefield);
        }
        settle(&mut branch);
        for (id, n) in [
            (source, u64::from(blinked)),
            (other, 1),
            (kindred, 1),
            (enemy, 0),
            (bear, 0),
        ] {
            assert_eq!(branch.counter_count(id, CounterKind::PlusOne), n);
        }
    }
}
