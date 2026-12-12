use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SEARCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeForManaValue {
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
                skip: 1,
            },
            Instruction::SearchSacrificedManaValue {
                kinds: 1,
                increment: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn search_uses_exact_mana_value_of_creature_sacrificed_during_resolution() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SEARCHER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let found = put(&mut game, player, "Inspiring Overseer", Zone::Library);
    let too_small = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let wrong_type = put(&mut game, player, "Divination", Zone::Library);

    cast(&mut game, source, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.object_view(donor).zone, Zone::Battlefield);
    assert_eq!(declined.object_view(found).zone, Zone::Library);

    let object = game.object_ref(donor);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    reject(&mut game, Action::ChooseSearch { card: too_small });
    reject(&mut game, Action::ChooseSearch { card: wrong_type });
    act(&mut game, Action::ChooseSearch { card: found });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
}
