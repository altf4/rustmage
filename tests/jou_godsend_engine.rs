//! An Equipment's untargeted blocking-event choice and exact exile links.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureBlocksOrBecomesBlocked,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileBlockingOpponentLinked(0),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }],
    )],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCannotCastAbilityLinkedNames(
                0,
            )],
        },
    ],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(3, &[]))],
    ..CardRules::EMPTY
};
const BEARER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (named("Short Sword"), &EQUIPMENT),
        (named("Grizzly Bears"), &BEARER),
        (named("Bear Cub"), &PROTECTED),
        (named("Opt"), &COPY),
    ])
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    pass_pair(game);
    pass_pair(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
}

fn resolve_exile(game: &mut Game, chosen: ObjectRef) {
    let action = Action::SelectResolutionExile { object: chosen };
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut other = game.clone();
    other.apply_index(actor, game.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), other.snapshot());
    other.restore(&before).unwrap();
    act(&mut other, action);
    assert_eq!(game.snapshot(), other.snapshot());
}

fn fight(blocking: bool) -> (Game, CardId, CardId, [ObjectRef; 2]) {
    let mut game = scenario(P);
    let controller = if blocking { Q } else { P };
    let equipment = put(&mut game, controller, "Short Sword", Zone::Battlefield);
    let wearer = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(wearer)));
    let others = ["Bear Cub", "Hill Giant"]
        .map(|name| put(&mut game, controller.other(), name, Zone::Battlefield));
    put(&mut game, P, "Island", Zone::Battlefield);
    if blocking {
        attack(&mut game, &others);
    } else {
        attack(&mut game, &[wearer]);
    }
    for other in others {
        let (blocker, attacker) = if blocking {
            (wearer, other)
        } else {
            (other, wearer)
        };
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = &game.state.stack[0];
    assert_eq!(trigger.controller, controller);
    assert_eq!(trigger.source().unwrap().object, game.object_ref(equipment));
    assert!(trigger.targets.is_empty());
    let opponents = others.map(|card| game.object_ref(card));
    (game, equipment, wearer, opponents)
}

#[test]
fn multiple_attackers_or_blockers_produce_one_optional_untargeted_choice() {
    let _scope = rules();
    for blocking in [false, true] {
        let (mut game, equipment, wearer, opponents) = fight(blocking);
        let controller = game.object_view(equipment).controller;
        let stranger = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(stranger)));
        game.move_object(wearer, Zone::Graveyard);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(controller));
        let offered: Vec<_> = game
            .legal_actions()
            .iter()
            .filter_map(|action| match action {
                Action::SelectResolutionExile { object } => Some(*object),
                _ => None,
            })
            .collect();
        assert_eq!(offered, opponents);
        for bad in [stranger, equipment] {
            let object = game.object_ref(bad);
            reject(&mut game, Action::SelectResolutionExile { object });
        }
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert!(decline.observe(controller).ability_exile_links.is_empty());
        assert!(opponents.iter().all(|r| decline.on_battlefield(r.card)));
        for chosen in opponents {
            let mut accepted = game.clone();
            resolve_exile(&mut accepted, chosen);
            assert_eq!(accepted.object_view(chosen.card).zone, Zone::Exile);
            let links = accepted.observe(controller).ability_exile_links;
            assert_eq!(links.len(), 1);
            assert_eq!(links[0].link, 0);
            assert_eq!(links[0].exile.source, game.object_ref(equipment));
            assert_eq!(links[0].exile.exiled, accepted.object_ref(chosen.card));
            assert!(accepted.state.stack.is_empty());
        }
    }
}

#[test]
fn departing_equipment_does_not_cancel_the_exile_and_blinks_are_new_objects() {
    let _scope = rules();
    let (mut game, equipment, _, [first, second]) = fight(false);
    game.move_object(first.card, Zone::Graveyard);
    game.move_object(first.card, Zone::Battlefield);
    assert_ne!(game.object_ref(first.card), first);
    let mut none = game.clone();
    none.move_object(second.card, Zone::Graveyard);
    settle(&mut none);
    assert!(none.on_battlefield(first.card));
    assert!(none.observe(P).ability_exile_links.is_empty());

    game.move_object(equipment, Zone::Graveyard);
    game.move_object(equipment, Zone::Battlefield);
    pass_pair(&mut game);
    for object in [first, game.object_ref(first.card)] {
        reject(&mut game, Action::SelectResolutionExile { object });
    }
    resolve_exile(&mut game, second);
    assert_eq!(game.object_view(second.card).zone, Zone::Exile);
    assert!(can_cast_name(&game, Q, "Hill Giant"));
}

fn can_cast_name(game: &Game, actor: Player, name: &str) -> bool {
    let mut branch = game.clone();
    branch.state.active = actor;
    branch.state.priority = actor;
    branch.state.step = Step::Main2;
    branch.state.players[actor.index()].mana = [6; 6];
    let card = put(&mut branch, actor, name, Zone::Hand);
    let allowed = branch.legal_actions().iter().any(|a| {
        matches!(a,
        Action::AnnounceCast { card: id } | Action::Cast {card:id,..} if *id == card)
    });
    if !allowed {
        reject(&mut branch, Action::AnnounceCast { card });
    }
    allowed
}

#[test]
fn copied_trigger_exiles_another_card_and_each_name_tracks_exact_source_and_exile() {
    let _scope = rules();
    let (mut game, equipment, _, [first, second]) = fight(false);
    let island = game
        .state
        .objects
        .iter()
        .position(|object| object.card == Card::Island)
        .unwrap() as CardId;
    act(&mut game, Action::TapMana { card: island });
    let copy = put(&mut game, P, "Opt", Zone::Hand);
    let original = game.state.stack[0].id;
    cast(&mut game, copy, Some(Target::Stack(original)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    resolve_exile(&mut game, first);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectResolutionExile { object: first });
    resolve_exile(&mut game, second);
    assert_eq!(game.observe(Q).ability_exile_links.len(), 2);
    for name in ["Bear Cub", "Hill Giant"] {
        assert!(!can_cast_name(&game, Q, name));
        assert!(can_cast_name(&game, P, name));
    }
    assert!(can_cast_name(&game, Q, "Grizzly Bears"));
    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(equipment), Q, None);
    assert!(!can_cast_name(&stolen, P, "Bear Cub"));
    assert!(can_cast_name(&stolen, Q, "Bear Cub"));
    game.move_object(first.card, Zone::Graveyard);
    game.move_object(first.card, Zone::Exile);
    assert!(can_cast_name(&game, Q, "Bear Cub"));
    assert!(!can_cast_name(&game, Q, "Hill Giant"));
    game.move_object(equipment, Zone::Graveyard);
    assert_eq!(game.object_view(second.card).zone, Zone::Exile);
    assert!(can_cast_name(&game, Q, "Hill Giant"));
}

#[test]
fn the_equipment_controller_chooses_even_when_its_bearer_is_an_opponent_and_tokens_leave_no_link() {
    let _scope = rules();
    let mut game = scenario(P);
    let equipment = put(&mut game, P, "Short Sword", Zone::Battlefield);
    let wearer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(wearer)));
    game.record_control(game.object_ref(equipment), Q, None);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(
        Q,
        named("@token/shapeshifter_1_1_colorless_changeling"),
        1,
        false,
    );
    assert!(!game.advance_replacements(false));
    assert!(!game.advance_entries());
    let object = game.object_ref(token);
    attack(&mut game, &[wearer]);
    act(
        &mut game,
        Action::Block {
            blocker: token,
            attacker: wearer,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].controller, Q);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    resolve_exile(&mut game, object);
    assert!(!game.on_battlefield(token));
    assert!(game.observe(P).ability_exile_links.is_empty());
}
