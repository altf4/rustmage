//! Scry event counts, replacement of the library bottom and source-linked plays.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ScryToBottom,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileLibraryBottomForScryLinked],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileOnOwnTurn],
    }],
    ..CardRules::EMPTY
};
const SCRY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Scry(2)]),
    ..CardRules::EMPTY
};
const SURVEIL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Surveil(2)]),
    ..CardRules::EMPTY
};

fn arrange(game: &mut Game, card: CardId, destination: LibraryDestination) {
    act(game, Action::ArrangeLibrary { card, destination });
}

fn begin_arrangement(game: &mut Game, spell: CardId) {
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::EffectLibrary { .. }));
}

#[test]
fn scry_captures_count_only_and_exiles_the_current_bottom_on_resolution() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::LightningBolt, &SCRY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let anchor = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let land = spawn(&mut game, p, Card::Forest, Zone::Library);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
    let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    begin_arrangement(&mut game, spell);
    assert!(game.observe(p.other()).library_choice.is_none());
    let initial = game.snapshot();
    let mut indexed = game.clone();
    let first = Action::ArrangeLibrary {
        card: land,
        destination: LibraryDestination::Bottom,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &first)
        .unwrap();
    act(&mut game, first);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    arrange(&mut game, bear, LibraryDestination::Bottom);
    let count = game
        .observe(p.other())
        .stack
        .last()
        .unwrap()
        .scried_to_bottom;
    assert_eq!(count.map(|n| n.get()), Some(2));
    let mut changed = game.clone();
    changed.move_object(land, Zone::Hand);
    let replacement = changed.state.players[p.index()].library[1];
    settle(&mut changed);
    for id in [bear, replacement] {
        assert_eq!(changed.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(changed.object_view(land).zone, Zone::Hand);

    let mut gone = game.clone();
    gone.move_object(anchor, Zone::Hand);
    gone.move_object(anchor, Zone::Battlefield);
    settle(&mut gone);
    assert_eq!(gone.object_view(land).zone, Zone::Exile);
    reject(&mut gone, Action::PlayLand { card: land });
    reject(&mut gone, Action::AnnounceExile { card: bear });

    settle(&mut game);
    let mut other_turn = game.clone();
    other_turn.state.active = p.other();
    reject(&mut other_turn, Action::PlayLand { card: land });
    reject(&mut other_turn, Action::AnnounceExile { card: bear });
    let mut no_mana = game.clone();
    no_mana.state.players[p.index()].mana = [0; 6];
    reject(&mut no_mana, Action::AnnounceExile { card: bear });
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    act(&mut game, Action::AnnounceExile { card: bear });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);

    indexed.restore(&initial).unwrap();
    arrange(&mut indexed, land, LibraryDestination::Top);
    arrange(&mut indexed, bear, LibraryDestination::Top);
    assert!(indexed.state.stack.is_empty());
    assert_eq!(indexed.object_view(land).zone, Zone::Library);
}

#[test]
fn surveilling_and_an_opponents_scry_do_not_trigger_the_source() {
    for (caster, fixture, destination) in [
        (Player::P0, &SURVEIL, LibraryDestination::Graveyard),
        (Player::P1, &SCRY, LibraryDestination::Bottom),
    ] {
        let _rules =
            fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::LightningBolt, fixture)]);
        let mut game = scenario(caster);
        spawn(&mut game, Player::P0, Card::HillGiant, Zone::Battlefield);
        let a = spawn(&mut game, caster, Card::Forest, Zone::Library);
        let b = spawn(&mut game, caster, Card::Forest, Zone::Library);
        let spell = spawn(&mut game, caster, Card::LightningBolt, Zone::Hand);
        begin_arrangement(&mut game, spell);
        arrange(&mut game, a, destination);
        arrange(&mut game, b, destination);
        assert!(game.state.stack.is_empty());
        assert!(game.state.players[caster.index()].scried_or_surveilled_this_turn);
    }
}
