use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SEARCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter::CREATURE,
                SacrificeValue::ManaValue,
                1,
            ),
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

const DONOR_CEILING_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchSacrificedManaValueAtMost {
                kinds: CREATURE_KIND,
                increment: 2,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_paid_creature_donor_sets_an_inclusive_search_ceiling_and_resolution_exiles_the_spell() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DONOR_CEILING_SEARCH)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, definition, Zone::Hand);
        let foreign = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        reject(&mut game, Action::AnnounceCast { card: spell });
        let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let below = put(&mut game, player, "Llanowar Elves", Zone::Library);
        let at_ceiling = put(&mut game, player, "Hill Giant", Zone::Library);
        let above = put(&mut game, player, "Serra Angel", Zone::Library);
        let wrong_type = put(&mut game, player, "Opt", Zone::Library);

        act(&mut game, Action::AnnounceCast { card: spell });
        let foreign = game.object_ref(foreign);
        reject(&mut game, Action::ChooseAdditionalCost { object: foreign });
        let object = game.object_ref(donor);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
        assert_eq!(game.object_view(spell).zone, Zone::Stack);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let view = game.observe(player).search_choice.unwrap();
        assert!(game.observe(opponent).search_choice.is_none());
        for allowed in [below, at_ceiling] {
            assert!(view.cards.iter().any(|card| card.reference.card == allowed));
        }
        for card in [above, wrong_type] {
            reject(&mut game, Action::ChooseSearch { card });
        }

        let snapshot = game.snapshot();
        let pick = Action::ChooseSearch { card: below };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == pick)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, pick.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, pick);
        assert_eq!(indexed.snapshot(), game.snapshot());
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(below).zone, Zone::Battlefield);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);

        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::FinishSearch);
        settle(&mut indexed);
        assert_eq!(indexed.object_view(at_ceiling).zone, Zone::Library);
        assert_eq!(indexed.object_view(spell).zone, Zone::Exile);
    }
}
