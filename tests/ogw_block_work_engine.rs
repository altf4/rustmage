//! Compare one immutable block declaration against an entire defensive line.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const LIMIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitBlocksByGreaterToughnessThisTurn],
    ),
    ..CardRules::EMPTY
};
const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentBonusForSharedCreatureTypes],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tougher_blocker_restriction_shares_stat_rows_across_candidates_and_attackers() {
    let equipment = Card::from_name("Bone Saw").unwrap();
    let _scope = fixture_rules::activate(&[(Card::Divination, &LIMIT), (equipment, &GEAR)]);
    let p = Player::P0;
    let defender = p.other();
    for equipped in [false, true] {
        for attackers in [1, 8, 40] {
            let mut g = scenario(p);
            let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
            cast(&mut g, spell, None);
            settle(&mut g);
            let army: Vec<_> = (0..attackers)
                .map(|_| put(&mut g, p, "Hill Giant", Zone::Battlefield))
                .collect();
            let blockers: Vec<_> = (0..40)
                .map(|_| {
                    let host = put(
                        &mut g,
                        defender,
                        if equipped { "Bear Cub" } else { "Rat Colony" },
                        Zone::Battlefield,
                    );
                    if equipped {
                        let id = spawn(&mut g, defender, equipment, Zone::Battlefield);
                        g.state.objects[id as usize].attached_to = Some(g.object_ref(host));
                    }
                    host
                })
                .collect();
            let forbidden = put(&mut g, defender, "Ornithopter", Zone::Battlefield);
            g.state.attackers.extend(army.iter().map(|&card| Attacker {
                card,
                defender: Some(CombatDefender::Player(defender)),
                blocked: false,
            }));
            g.state.step = Step::Blockers;
            g.state.pending = Pending::Blockers;
            let before = g.snapshot();
            let mut expected = vec![Action::Concede, Action::FinishBlockers];
            for &blocker in &blockers {
                expected.extend(
                    army.iter()
                        .map(|&attacker| Action::Block { blocker, attacker }),
                );
            }
            Game::take_layered_stat_work();
            let menu = g.legal_action_space();
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 6 * blockers.len(),
                "{visits} provider rows with {attackers} attackers, equipped={equipped}"
            );
            // Large combats may return a manual suffix. The indexed prefix
            // must preserve blocker-major declaration order.
            assert!(expected.starts_with(&menu.choices));
            assert!(menu.choices.len() > 2);
            if !menu.manual_actions || attackers == 1 {
                assert_eq!(menu.choices.len(), expected.len());
            }
            let attacker = *army.last().unwrap();
            reject(
                &mut g,
                Action::Block {
                    blocker: forbidden,
                    attacker,
                },
            );
            assert_eq!(g.snapshot(), before);
            let mut raw = g.clone();
            Game::take_block_pair_checks();
            Game::take_layered_stat_work();
            act(&mut raw, expected.last().unwrap().clone());
            let (direct, _) = Game::take_layered_stat_work();
            assert!(
                direct <= 6 * blockers.len(),
                "{direct} rows for one proposal"
            );
            assert_eq!(Game::take_block_pair_checks(), 1);
            let mut indexed = g.clone();
            let index = menu.choices.len() - 1;
            indexed.apply_index(defender, g.revision(), index).unwrap();
            if index + 1 != expected.len() {
                raw = g.clone();
                act(&mut raw, expected[index].clone());
            }
            assert_eq!(raw.snapshot(), indexed.snapshot());
            indexed.restore(&before).unwrap();
            assert_eq!(indexed.snapshot(), g.snapshot());
        }
    }
}
