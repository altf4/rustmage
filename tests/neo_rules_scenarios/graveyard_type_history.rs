//! Kami of Transience reads the owner's turn history even if it arrived in the graveyard later.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RECUR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                guard: StepGuard::OwnedPermanentTypePutIntoGraveyardThisTurn(32),
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceInZone {
                zone: TargetZone::Graveyard,
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn end(game: &mut Game) {
    game.state.step = Step::Main2;
    passes(game);
    assert_eq!(game.state.step, Step::End);
}
fn destroy(game: &mut Game, player: Player, card: CardId) {
    let spell = put(game, player, "Disenchant", Zone::Hand);
    cast(game, spell, Some(Target::Card(card)));
    settle(game);
}

#[test]
fn stolen_enchantment_goes_to_its_owners_graveyard_and_later_arrivals_trigger_on_either_end_step() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RECUR)]);
    let owner = Player::P0;
    for active in [owner, owner.other()] {
        let mut game = scenario(active);
        let stolen = put(&mut game, owner, "Phyrexian Arena", Zone::Battlefield);
        game.change_controller(game.object_ref(stolen), owner.other());
        destroy(&mut game, active, stolen);
        game.move_object(stolen, Zone::Exile);
        let kami = put(&mut game, owner, "Hill Giant", Zone::Hand);
        game.move_object(kami, Zone::Graveyard);
        let foreign = put(&mut game, owner.other(), "Hill Giant", Zone::Graveyard);
        assert_eq!(
            game.observe(active).players[owner.index()].permanent_types_put_into_graveyard,
            Some(32)
        );
        end(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].source.unwrap().id, kami);

        let mut stale = game.clone();
        stale.move_object(kami, Zone::Exile);
        stale.move_object(kami, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(kami).zone, Zone::Graveyard);

        passes(&mut game);
        let checkpoint = game.snapshot();
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.object_view(kami).zone, Zone::Graveyard);
        game.restore(&checkpoint).unwrap();
        let action = Action::ChooseOptional { accept: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(owner, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.object_view(kami).zone, Zone::Hand);
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    }
}

#[test]
fn graveyard_arrival_requires_a_battlefield_enchantment_and_an_actual_graveyard_destination() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RECUR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let discarded = put(&mut game, player, "Phyrexian Arena", Zone::Hand);
    game.move_object(discarded, Zone::Graveyard);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.move_object(bearer, Zone::Graveyard);
    let redirected = put(&mut game, player, "Phyrexian Arena", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    destroy(&mut game, player, redirected);
    assert_eq!(game.object_view(redirected).zone, Zone::Exile);
    let kami = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    end(&mut game);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(kami).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player).players[player.index()].permanent_types_put_into_graveyard,
        Some(1)
    );
    passes(&mut game);
    assert_eq!(
        game.observe(player).players[player.index()].permanent_types_put_into_graveyard,
        None
    );
}
