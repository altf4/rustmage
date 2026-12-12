use crate::support::*;
use rustmage::ManaRestrictionView;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const ZERO: Mana = [0; 6];
const ACT: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const fn tap_ability(program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program,
        ..ACT
    }
}
const DRAW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        colored: BLUE,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    ..ACT
};
const fn tagged(restriction: ManaRestriction) -> ManaQuality {
    ManaQuality {
        restriction,
        spell_bonus: ManaSpellBonus::None,
        retention: ManaRetention::Step,
    }
}
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        tap_ability(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(BLUE),
            quality: &tagged(ManaRestriction::InstantSorceryOrDisturb),
        })]),
        DRAW,
    ],
    ..CardRules::EMPTY
};
const GRAVE: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        tap_ability(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(BLUE),
            quality: &tagged(ManaRestriction::CastFromOwnGraveyard),
        })]),
        DRAW,
    ],
    ..CardRules::EMPTY
};

#[test]
fn disturb_and_graveyard_mana_agree_before_during_and_after_announcement() {
    for (rules, restriction, instant_from_hand) in [
        (
            &OBSERVER,
            ManaRestrictionView::InstantSorceryOrDisturb,
            true,
        ),
        (&GRAVE, ManaRestrictionView::CastFromOwnGraveyard, false),
    ] {
        let _rules = fixture_rules::activate(&[(Card::HillGiant, rules)]);
        for p in [Player::P0, Player::P1] {
            let mut root = scenario(p);
            let source = put(&mut root, p, "Hill Giant", Zone::Battlefield);
            let disturb = put(&mut root, p, "Lantern Bearer", Zone::Graveyard);
            let front = put(&mut root, p, "Lantern Bearer", Zone::Hand);
            let instant = put(&mut root, p, "Opt", Zone::Hand);
            let flashback = put(&mut root, p, "Think Twice", Zone::Graveyard);
            root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];

            let tap = Action::ActivateMana {
                card: source,
                ability: 0,
                payment: ZERO,
                counter_payment: Counters::default(),
                production: BLUE,
            };
            let announce = Action::AnnounceDisturb {
                object: root.object_ref(disturb),
                flash_surcharge: false,
            };
            let mut floated = root.clone();
            act(&mut floated, tap.clone());
            assert_eq!(floated.observe(p).mana_lots[0].restriction, restriction);
            for mut g in [root, floated] {
                reject(&mut g, Action::AnnounceCast { card: front });
                reject(
                    &mut g,
                    Action::AnnounceActivate {
                        card: source,
                        ability: 1,
                        counter_payment: Counters::default(),
                    },
                );
                assert_eq!(
                    g.legal_actions()
                        .contains(&Action::AnnounceCast { card: instant }),
                    instant_from_hand
                );
                if !instant_from_hand {
                    reject(&mut g, Action::AnnounceCast { card: instant });
                }
                let mut grave = g.clone();
                act(&mut grave, Action::AnnounceFlashback { card: flashback });
                if !grave.state.objects[source as usize].tapped {
                    act(&mut grave, tap.clone());
                }
                pay(&mut grave);
                assert_eq!(
                    grave.state.stack.last().unwrap().cast.unwrap().method,
                    CastMethod::Flashback
                );

                let saved = g.snapshot();
                let mut indexed = g.clone();
                let index = g
                    .legal_actions()
                    .iter()
                    .position(|a| a == &announce)
                    .unwrap();
                indexed.apply_index(p, indexed.revision(), index).unwrap();
                act(&mut g, announce.clone());
                assert_eq!(g.snapshot(), indexed.snapshot());
                indexed.restore(&saved).unwrap();
                assert!(indexed.legal_actions().contains(&announce));
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(source),
                    },
                );
                if !g.state.objects[source as usize].tapped {
                    act(&mut g, tap.clone());
                }
                pay(&mut g);
                let cast = g.state.stack.last().unwrap().cast.unwrap();
                assert_eq!(cast.method, CastMethod::Disturb);
                assert_eq!(cast.payment, [0, 1, 0, 0, 0, 2]);
            }
        }
    }
}
