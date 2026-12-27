use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const HIDDEN_HAND: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[
                Instruction::ExileTargetHandFaceDownLinked,
                Instruction::DrawScaled(PlayerSet::Targeted, AmountValue::MovedCount),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    ..CardRules::EMPTY
};

fn put_ability_on_stack(game: &mut Game, target: Player) -> CardId {
    let source = put(game, Player::P0, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    source
}

#[test]
fn linked_hand_is_hidden_from_both_seats_and_returns_only_from_the_original_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIDDEN_HAND)]);
    let owner = Player::P1;
    let mut game = scenario(Player::P0);
    let known = put(&mut game, owner, "Island", Zone::Hand);
    let private = put(&mut game, owner, "Swamp", Zone::Hand);
    let known_ref = game.object_ref(known);
    game.remember_public_hand(known_ref);
    let source = put_ability_on_stack(&mut game, owner);
    let source_ref = game.object_ref(source);
    settle(&mut game);

    for viewer in [Player::P0, Player::P1] {
        let view = game.observe(viewer);
        assert_eq!(view.face_down_exile_links.len(), 2);
        assert!(
            view.face_down_exile_links
                .iter()
                .all(|row| row.source == source_ref && row.owner == owner)
        );
        assert!(!view.known_hand.contains(&known_ref));
        for id in [known, private] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
            assert!(!game.can_view_hideaway(viewer, game.object_ref(id)));
        }
    }
    assert_eq!(game.hand_count(owner), 2);
    let mut bounced = game.clone();
    bounced.move_object(source, Zone::Hand);
    bounced.prepare_triggers();
    settle(&mut bounced);
    assert_eq!(bounced.object_view(known).zone, Zone::Exile);

    game.move_object(source, Zone::Graveyard);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(known).zone, Zone::Hand);
    assert_eq!(game.object_view(private).zone, Zone::Hand);
    assert_eq!(game.hand_count(owner), 4);
    assert!(game.observe(owner.other()).face_down_exile_links.is_empty());
    assert!(
        !game
            .observe(owner.other())
            .known_hand
            .contains(&game.object_ref(known))
    );
}

#[test]
fn source_departure_before_its_enter_trigger_cannot_return_the_later_pile() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIDDEN_HAND)]);
    let owner = Player::P1;
    let mut game = scenario(Player::P0);
    let exiled = put(&mut game, owner, "Island", Zone::Hand);
    let source = put_ability_on_stack(&mut game, owner);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);

    game.move_object(source, Zone::Battlefield);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Player::P0),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);
}
