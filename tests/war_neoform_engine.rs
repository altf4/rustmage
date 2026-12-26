use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const TRANSFORM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchSacrificedManaValueWithEntryCounters {
            kinds: 1,
            increment: 1,
            counters: &[(CounterKind::PlusOne, 1)],
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
                keywords: Keywords::NONE,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn the_actual_sacrificed_mana_value_selects_the_card_and_entry_doubles_the_counter() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TRANSFORM)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let match_card = put(&mut game, player, "Centaur Courser", Zone::Library);
        let incorrect = put(&mut game, player, "Hill Giant", Zone::Library);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        let foreign = game.object_ref(enemy);
        reject(&mut game, Action::ChooseAdditionalCost { object: foreign });
        let object = game.object_ref(victim);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        reject(&mut game, Action::ChooseSearch { card: incorrect });
        act(&mut game, Action::ChooseSearch { card: match_card });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        assert_eq!(game.object_view(match_card).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(match_card, CounterKind::PlusOne), 2);
    }
}
