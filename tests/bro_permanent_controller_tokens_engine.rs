//! Find both eligible controllers before any token enters or artifact or enchantment leaves.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BEAR: Card = Card::from_catalogue_id(5414);
const CREATE_AND_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensFor {
                players: PlayerSet::ControllingAnyKind(16 | 32),
                token: BEAR,
                amount: 1,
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
    let p = Player::P1;
    for (rules, expected) in [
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
