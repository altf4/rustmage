use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ARTIFACT: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 16,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeManaValue { value: None },
                filter: SacrificeFilter {
                    kinds: 16,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: false,
                    nonland: false,
                    subtype: None,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueLessThanX {
            base: &ARTIFACT,
            x: None,
        }),
        program: &[
            Instruction::ActivationNonmanaX,
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefield,
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn strict_sacrifice_value_is_legal_only_with_a_fundable_greater_artifact_and_current_target() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let welder = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let zero = put(&mut g, player, "Mox Jasper", Zone::Battlefield);
        let grave_zero = put(&mut g, player, "Mox Jasper", Zone::Graveyard);
        let announced = Action::AnnounceActivate {
            card: welder,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, announced.clone());
        let payer = put(&mut g, player, "Hoard Hauler", Zone::Battlefield);
        let equal = put(&mut g, player, "Hoard Hauler", Zone::Graveyard);
        let lower = put(&mut g, player, "Ghost Vacuum", Zone::Graveyard);
        let opposing = put(&mut g, player.other(), "Mox Jasper", Zone::Graveyard);
        act(&mut g, announced);
        assert_eq!(
            g.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 4,
                maximum: 4
            }]
        );
        reject(&mut g, Action::ChooseX { value: 0 });
        let saved = g.snapshot();
        let revision = g.revision();
        let choose = Action::ChooseX { value: 4 };
        let index = g
            .legal_actions()
            .iter()
            .position(|action| action == &choose)
            .unwrap();
        let mut sibling = g.clone();
        sibling.apply_index(player, revision, index).unwrap();
        act(&mut g, choose);
        assert_eq!(sibling.snapshot(), g.snapshot());
        sibling.restore(&saved).unwrap();
        assert_eq!(
            sibling.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        for invalid in [equal, payer, opposing] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
        }
        assert!(g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(grave_zero)
        }));
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(lower),
            },
        );
        for _ in 0..10 {
            if g.state.announcing.is_none() {
                break;
            }
            let actions = g.legal_actions();
            if actions.contains(&Action::BeginOrderedCosts) {
                act(&mut g, Action::BeginOrderedCosts);
            } else if actions.contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            } else if let Some(action) = actions
                .iter()
                .find(|a| matches!(a, Action::ChooseCastCost { .. }))
            {
                act(&mut g, action.clone());
            } else if matches!(g.state.pending, Pending::AdditionalCost { .. }) {
                let wrong = g.object_ref(zero);
                reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
                let payment = g.object_ref(payer);
                act(&mut g, Action::ChooseAdditionalCost { object: payment });
            } else {
                pay(&mut g);
            }
        }
        assert!(g.state.announcing.is_none());
        assert_eq!(g.object_view(payer).zone, Zone::Graveyard);
        assert!(g.object_view(welder).tapped);
        settle(&mut g);
        assert!(g.on_battlefield(lower));
        assert!(g.keywords(lower).contains(Keywords::HASTE));
        g.finish_cleanup();
        assert!(!g.keywords(lower).contains(Keywords::HASTE));
    }
}
