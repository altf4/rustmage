//! An exact graveyard exile only rewards the actual exile destination.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEATHGORGE: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::May { skip: 5 },
            Instruction::ExileTargetsRemember,
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::Kinds(1),
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::ExcludingKinds(1),
                skip: 1,
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn exact_graveyard_exile_distinguishes_creature_noncreature_and_missing_target() {
    let host = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(host, &DEATHGORGE)]);
    let player = Player::P0;
    let mut start = scenario(player);
    let creature = put(&mut start, player, "Bear Cub", Zone::Graveyard);
    let land = put(&mut start, player.other(), "Forest", Zone::Graveyard);
    let crypt = put(&mut start, player, "Tormod's Crypt", Zone::Battlefield);
    let source = spawn(&mut start, player, host, Zone::Hand);
    cast(&mut start, source, None);
    act(&mut start, Action::Pass);
    act(&mut start, Action::Pass);

    let mut life = start.clone();
    target(&mut life, Target::Card(creature));
    act(&mut life, Action::Pass);
    act(&mut life, Action::Pass);
    act(&mut life, Action::ChooseOptional { accept: true });
    settle(&mut life);
    assert_eq!(life.object_view(creature).zone, Zone::Exile);
    assert_eq!(life.state.players[player.index()].life, 22);
    assert_eq!(life.object_view(source).power, 3);

    target(&mut start, Target::Card(land));
    let mut grows = start.clone();
    act(&mut grows, Action::Pass);
    act(&mut grows, Action::Pass);
    let mut decline = grows.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Graveyard);
    assert_eq!(decline.object_view(source).power, 3);
    act(&mut grows, Action::ChooseOptional { accept: true });
    settle(&mut grows);
    assert_eq!(grows.object_view(land).zone, Zone::Exile);
    assert_eq!(grows.object_view(source).power, 4);
    assert_eq!(grows.state.players[player.index()].life, 20);

    act(
        &mut start,
        Action::AnnounceActivate {
            card: crypt,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target(&mut start, Target::Player(player.other()));
    if start
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut start);
    }
    settle(&mut start);
    assert_eq!(start.object_view(land).zone, Zone::Exile);
    assert_eq!(start.object_view(source).power, 3);
    assert_eq!(start.state.players[player.index()].life, 20);
}
