//! Land abilities borrowed from either graveyard use the borrowing permanent.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const ALL_GRAVEYARD_LANDS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::BorrowAllGraveyardLandActivations],
    }],
    ..CardRules::EMPTY
};

#[test]
fn both_graveyards_supply_land_abilities_to_the_exact_borrower() {
    let tome = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(tome, &ALL_GRAVEYARD_LANDS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let borrower = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let forest = put(&mut game, player.other(), "Forest", Zone::Graveyard);
        let expanse = put(&mut game, player, "Terramorphic Expanse", Zone::Graveyard);
        let elf = put(&mut game, player.other(), "Llanowar Elves", Zone::Graveyard);
        let forest_ref = game.object_ref(forest);
        let expanse_ref = game.object_ref(expanse);
        let borrowing = game.observe(player).graveyard_borrowed_abilities.unwrap();
        assert!(
            borrowing
                .iter()
                .any(|ability| ability.graveyard == forest_ref)
        );
        assert!(
            borrowing
                .iter()
                .any(|ability| ability.graveyard == expanse_ref)
        );
        assert!(
            !borrowing
                .iter()
                .any(|ability| ability.graveyard.card == elf)
        );

        let legal = game.legal_actions();
        let index = legal.iter().position(|action| matches!(action,
            Action::AnnounceGraveyardBorrowedMana { card, graveyard, production, .. }
                if *card == borrower && *graveyard == forest_ref && *production == [0, 0, 0, 0, 1, 0]
        )).unwrap();
        let mana = legal[index].clone();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        act(&mut raw, mana.clone());
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        for branch in [&mut raw, &mut indexed] {
            if matches!(branch.state.pending, Pending::PayCosts { .. }) {
                pay(branch);
            }
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert!(raw.object_view(borrower).tapped);
        assert_eq!(raw.state.players[player.index()].mana[4], 1);
        assert_eq!(raw.object_view(forest).zone, Zone::Graveyard);

        game.move_object(forest, Zone::Exile);
        reject(&mut game, mana);
        choose(&mut game, |action| {
            matches!(action,
                Action::AnnounceGraveyardBorrowedAbility { card, graveyard, .. }
                    if *card == borrower && *graveyard == expanse_ref
            )
        });
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let found = game.state.players[player.index()].library[0];
        act(&mut game, Action::ChooseSearch { card: found });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(found).zone, Zone::Battlefield);
        assert!(game.object_view(found).tapped);
        assert_eq!(game.object_view(borrower).zone, Zone::Graveyard);
        assert_eq!(game.object_ref(expanse), expanse_ref);
        assert_eq!(game.object_view(expanse).zone, Zone::Graveyard);
    }
}
