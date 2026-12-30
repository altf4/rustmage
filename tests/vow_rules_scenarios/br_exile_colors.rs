use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXILE: Instruction = Instruction::ExileTopLibrary {
    players: PlayerSet::Controller,
    amount: AmountValue::Fixed(3),
    result: LibraryExile::Remember,
};
const CARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            EXILE,
            Instruction::GrantExiled(ExileGrant {
                access: ExileAccess::CastMatching(ExileCastColor::ExiledCard(ChoiceColor::Red)),
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
        ],
    ),
    ..CardRules::EMPTY
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            EXILE,
            Instruction::GrantExiled(ExileGrant {
                access: ExileAccess::CastMatching(ExileCastColor::Spell(ChoiceColor::Red)),
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn exiled_card_color_and_proposed_spell_color_produce_different_adventure_permissions() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CARD), (Card::Shock, &SPELL)]);
    let p = Player::P1;
    for (definition, physical) in [(Card::Divination, true), (Card::Shock, false)] {
        let mut game = scenario(p);
        let grant = spawn(&mut game, p, definition, Zone::Hand);
        let front_red = put(
            &mut game,
            p,
            "Picnic Ruiner // Stolen Goodies",
            Zone::Library,
        );
        let front_green = put(
            &mut game,
            p,
            "Questing Druid // Seek the Beast",
            Zone::Library,
        );
        let land = put(&mut game, p, "Mountain", Zone::Library);
        let outsider = put(&mut game, p, "Goblin Piker", Zone::Exile);
        put(&mut game, p, "Bear Cub", Zone::Battlefield);
        cast(&mut game, grant, None);
        settle(&mut game);
        for object in [front_red, front_green, land] {
            assert_eq!(game.object_view(object).zone, Zone::Exile);
        }
        let actions = game.legal_actions();
        for (action, accepted) in [
            (Action::AnnounceExile { card: front_red }, true),
            (Action::AnnounceExile { card: front_green }, false),
            (Action::AnnounceAdventure { card: front_red }, physical),
            (Action::AnnounceAdventure { card: front_green }, !physical),
            (Action::PlayLand { card: land }, false),
            (Action::AnnounceExile { card: outsider }, false),
        ] {
            assert_eq!(
                actions.contains(&action),
                accepted,
                "{action:?} via {definition:?}"
            );
            if !accepted {
                reject(&mut game, action);
            }
        }
        let mut independent = game.clone();
        let object = independent.object_ref(front_green);
        independent.grant_exile_play_permission(p, object, false);
        assert!(
            independent
                .legal_actions()
                .contains(&Action::AnnounceExile { card: front_green })
        );
        let before = game.snapshot();
        let adventure = if physical { front_red } else { front_green };
        act(&mut game, Action::AnnounceAdventure { card: adventure });
        game.restore(&before).unwrap();
        game.finish_cleanup();
        assert!(
            !game
                .legal_actions()
                .contains(&Action::AnnounceAdventure { card: adventure })
        );
    }
}
