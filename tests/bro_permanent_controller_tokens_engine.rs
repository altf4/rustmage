//! Find both eligible controllers before any token enters or artifact or enchantment leaves.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BEAR: Card = Card::from_catalogue_id(5414);
const CREATE_AND_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::ControllingAnyKind(16 | 32),
                token: BEAR,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 16 | 32,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_qualifying_controller_gets_one_bear_and_the_enchantment_witnesses_it_before_destruction() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &CREATE_AND_SWEEP)]);
    for mine in [false, true] {
        for theirs in [false, true] {
            let p = Player::P1;
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Divination", Zone::Hand);
            let enchantment = mine.then(|| put(&mut g, p, "Impact Tremors", Zone::Battlefield));
            let duplicate = mine.then(|| put(&mut g, p, "Short Bow", Zone::Battlefield));
            let stolen = theirs.then(|| {
                let id = put(&mut g, p, "Short Bow", Zone::Battlefield);
                g.record_control(g.object_ref(id), p.other(), None);
                id
            });
            let phased = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
            g.phase_out_batch(&[phased]);
            cast(&mut g, spell, None);
            settle(&mut g);
            for id in enchantment.into_iter().chain(duplicate).chain(stolen) {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
            for (player, qualifies) in [(p, mine), (p.other(), theirs)] {
                let tokens: Vec<_> = g.controlled_token_ids(player).collect();
                assert_eq!(tokens.len(), usize::from(qualifies));
                for id in tokens {
                    assert_eq!(g.state.objects[id as usize].card, BEAR);
                    assert_eq!(stats(&g, id), (2, 2));
                }
            }
            assert_eq!(
                g.state.players[p.other().index()].life,
                if mine { 19 } else { 20 }
            );
            assert_eq!(g.object_view(phased).zone, Zone::PhasedOut);
        }
    }
}

#[test]
fn life_and_damage_follow_the_departed_creatures_last_controller() {
    const PLAYER: PlayerSet = PlayerSet::TargetController;
    const POWER: AmountValue = AmountValue::TargetCreaturePower;
    const fn removal(effect: &'static [Instruction]) -> CardRules {
        CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
                effect,
            ),
            ..CardRules::EMPTY
        }
    }
    const GAIN: CardRules = removal(&[Instruction::Exile, Instruction::GainLife(PLAYER, 3)]);
    const GAIN_POWER: CardRules = removal(&[
        Instruction::Exile,
        Instruction::GainLifeScaled(PLAYER, POWER),
    ]);
    const LOSS: CardRules = removal(&[Instruction::Exile, Instruction::LoseLife(PLAYER, 3)]);
    const LOSS_POWER: CardRules = removal(&[
        Instruction::Exile,
        Instruction::LoseLifeScaled(PLAYER, POWER),
    ]);
    const DAMAGE: CardRules = removal(&[Instruction::Exile, Instruction::DamagePlayers(PLAYER, 3)]);
    const DAMAGE_POWER: CardRules = removal(&[
        Instruction::Exile,
        Instruction::DamagePlayersScaled(PLAYER, POWER),
    ]);
    const NESTED: CardRules = removal(&[
        Instruction::Exile,
        Instruction::GainLifeScaled(PLAYER, AmountValue::Sum(&[AmountValue::Fixed(1), POWER])),
    ]);
    let p = Player::P1;
    for (rules, expected) in [
        (&NESTED, 23),
        (&GAIN, 23),
        (&GAIN_POWER, 22),
        (&LOSS, 17),
        (&LOSS_POWER, 18),
        (&DAMAGE, 17),
        (&DAMAGE_POWER, 18),
    ] {
        let _scope = fixture_rules::activate(&[(Card::LightningBolt, rules)]);
        let mut g = scenario(p);
        let target = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.record_control(g.object_ref(target), p.other(), None);
        let spell = spawn(&mut g, p, Card::LightningBolt, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        assert_eq!(g.state.players[p.index()].life, 20);
        assert_eq!(g.state.players[p.other().index()].life, expected);
    }
}

#[test]
fn additional_sacrifice_freezes_power_for_target_and_player_damage() {
    use rustmage_core::cards::authored::CardExtras;
    const COST: AdditionalCost = AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 1,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
    };
    const NESTED: AmountValue =
        AmountValue::Sum(&[AmountValue::Fixed(1), AmountValue::SacrificeCostPower]);
    const TARGETED: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            &[Instruction::DamageScaled(NESTED)],
        ),
        extras: &CardExtras {
            additional_cost: Some(COST),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const PLAYERS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DamagePlayersScaled(
                PlayerSet::Opponent,
                NESTED,
            )],
        ),
        ..TARGETED
    };
    for targeted in [false, true] {
        let _scope = fixture_rules::activate(&[(
            Card::LightningBolt,
            if targeted { &TARGETED } else { &PLAYERS },
        )]);
        let p = Player::P0;
        let mut g = scenario(p);
        let cost = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[cost as usize].growth.power = 3;
        let spell = spawn(&mut g, p, Card::LightningBolt, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        if targeted {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
        }
        let object = g.object_ref(cost);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
        g.move_object(cost, Zone::Battlefield);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 14);
    }
}

#[test]
fn targeted_damage_reads_nested_target_power() {
    const POWER: AmountValue =
        AmountValue::Sum(&[AmountValue::Fixed(1), AmountValue::TargetCreaturePower]);
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::DamageScaled(POWER)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &RULES)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[bear as usize].growth.toughness = 5;
    let spell = spawn(&mut g, p, Card::LightningBolt, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).damage, 3);
}
