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
