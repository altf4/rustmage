use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::RevealTargetHandMayDiscardNonland { skip_if_chosen: 2 },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanentsMatching(&[
                    CostMatch::Kinds(1),
                    CostMatch::Subtype("Vehicle"),
                ]),
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn revealer_and_chooser_retain_separate_roles_and_a_decline_requires_an_eligible_permanent() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let victim = player.other();
        let land = put(&mut g, victim, "Mountain", Zone::Hand);
        let nonland = put(&mut g, victim, "Hill Giant", Zone::Hand);
        let vehicle = put(&mut g, player, "Hoard Hauler", Zone::Battlefield);
        let creature = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let ordinary = put(&mut g, player, "Mox Jasper", Zone::Battlefield);
        let enemy = put(&mut g, victim, "Bear Cub", Zone::Battlefield);
        g.grant_keyword_effects(
            &[vehicle],
            g.object_ref(vehicle),
            Keywords::PROTECTION_EVERYTHING,
        );
        let card = put(&mut g, player, "Divination", Zone::Hand);
        let mut only_land = g.clone();
        only_land.move_object(nonland, Zone::Graveyard);
        cast(&mut only_land, card, Some(Target::Player(victim)));
        act(&mut only_land, Action::Pass);
        act(&mut only_land, Action::Pass);
        assert!(
            only_land
                .legal_actions()
                .contains(&Action::ChooseEffectObject {
                    object: only_land.object_ref(vehicle)
                })
        );

        cast(&mut g, card, Some(Target::Player(victim)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let choose = |object| Action::ChooseHandCard {
            object: Some(object),
        };
        let offered = choose(g.object_ref(nonland));
        let wrong = choose(g.object_ref(land));
        reject(&mut g, wrong);
        let mut picked = g.clone();
        act(&mut picked, offered);
        settle(&mut picked);
        assert_eq!(picked.object_view(nonland).zone, Zone::Graveyard);
        assert_eq!(picked.counter_count(vehicle, CounterKind::PlusOne), 0);

        act(&mut g, Action::ChooseHandCard { object: None });
        for invalid in [ordinary, enemy] {
            let action = Action::ChooseEffectObject {
                object: g.object_ref(invalid),
            };
            reject(&mut g, action);
        }
        let action = Action::ChooseEffectObject {
            object: g.object_ref(vehicle),
        };
        assert!(g.legal_actions().contains(&Action::ChooseEffectObject {
            object: g.object_ref(creature)
        }));
        act(&mut g, action);
        settle(&mut g);
        assert_eq!(g.object_view(nonland).zone, Zone::Hand);
        assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 2);
    }
}
