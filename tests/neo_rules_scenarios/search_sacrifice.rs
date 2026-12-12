use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureSearchResult,
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Vehicle"),
                    SearchFilter::Subtype("Equipment"),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
            Instruction::IfSearchedCardCheaperThanSacrificed { skip: 1 },
            Instruction::Scry(2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1 | 16,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn searched_equipment_or_vehicle_compares_strictly_to_the_sacrificed_permanent() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P0;
    for (donor, selected, expects_scry) in [
        (
            Card::from_name("Hill Giant").unwrap(),
            Some("Swiftfoot Boots"),
            true,
        ),
        (Card::GrizzlyBears, Some("Swiftfoot Boots"), false),
        (Card::GrizzlyBears, Some("Mobile Homestead"), false),
        (Card::KaitoNinjaToken, Some("Swiftfoot Boots"), false),
        (Card::from_name("Hill Giant").unwrap(), None, false),
    ] {
        let mut g = scenario(p);
        let cost = spawn(&mut g, p, donor, Zone::Battlefield);
        let invalid = put(&mut g, p, "Forest", Zone::Battlefield);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let wrong = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let found = selected.map(|name| put(&mut g, p, name, Zone::Library));
        act(&mut g, Action::AnnounceCast { card: spell });
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(cost);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert!(!g.on_battlefield(cost));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert!(g.observe(p.other()).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: wrong });
        if let Some(card) = found {
            act(&mut g, Action::ChooseSearch { card });
            assert_eq!(g.object_view(card).zone, Zone::Library);
        }
        let saved = g.snapshot();
        let mut indexed = g.clone();
        let finish = Action::FinishSearch;
        let i = g.legal_actions().iter().position(|a| *a == finish).unwrap();
        indexed.apply_index(p, g.revision(), i).unwrap();
        act(&mut g, finish);
        assert_eq!(indexed.snapshot(), g.snapshot());
        indexed.restore(&saved).unwrap();
        assert!(indexed.observe(p).search_choice.is_some());
        if let Some(id) = found {
            assert!(g.on_battlefield(id));
        }
        assert_eq!(
            g.observe(p).library_choice.map(|v| v.remaining.len()),
            expects_scry.then_some(2)
        );
        assert!(g.observe(p.other()).library_choice.is_none());
    }
}
