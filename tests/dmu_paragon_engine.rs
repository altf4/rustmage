//! Exact once-per-turn graveyard permission and noncopiable departure ability.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAY: SourcePlayKind = SourcePlayKind::FilteredGraveyardPlay;
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
            spells: CastFilter::Permanent,
            maximum_mana_value: Some(3),
            lands: true,
            granted_trigger: Some(0),
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileDepartedSource,
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};

const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::HillGiant, &PROVIDER), (Card::Shock, &DESTROY)])
}

fn spell(card: CardId, source: ObjectRef) -> Action {
    Action::AnnounceSourceGraveyard {
        card,
        source,
        play_kind: PLAY,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn land(card: CardId, source: ObjectRef) -> Action {
    Action::PlaySourceGraveyardLand {
        card,
        source,
        play_kind: PLAY,
    }
}

fn destroy(game: &mut Game, actor: Player, subject: CardId) {
    let removal = put(game, actor, "Shock", Zone::Hand);
    cast(game, removal, Some(Target::Card(subject)));
    settle(game);
}

#[test]
fn a_land_play_spends_the_shared_use_and_its_grant_survives_the_provider() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let source = game.object_ref(provider);
        let forest = put(&mut game, player, "Forest", Zone::Graveyard);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Forest", Zone::Graveyard);
        let expensive = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let instant = put(&mut game, player, "Opt", Zone::Graveyard);
        let original = game.snapshot();
        assert!(game.legal_actions().contains(&spell(bear, source)));
        reject(&mut game, land(foreign, source));
        reject(&mut game, spell(expensive, source));
        reject(&mut game, spell(instant, source));

        let play_land = land(forest, source);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &play_land)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, play_land);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.state.land_played);
        assert_eq!(game.object_view(forest).zone, Zone::Battlefield);
        let grant = game.observe(player.other()).temporary_abilities[0];
        assert_eq!(grant.grantor, source);
        assert_eq!(grant.recipient, game.object_ref(forest));
        assert_eq!(game.observe(player).source_play_uses.len(), 1);
        reject(&mut game, spell(bear, source));

        destroy(&mut game, player, provider);
        assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
        game.record_control(game.object_ref(forest), player.other(), None);
        destroy(&mut game, player, forest);
        assert_eq!(game.object_view(forest).zone, Zone::Exile);
        assert_eq!(game.state.players[player.other().index()].life, 22);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert!(game.observe(player).temporary_abilities.is_empty());
        game.move_object(forest, Zone::Battlefield);
        destroy(&mut game, player, forest);
        assert_eq!(game.object_view(forest).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.other().index()].life, 22);
        game.restore(&original).unwrap();
        assert_eq!(game.snapshot(), original);
        assert!(game.legal_actions().contains(&spell(bear, source)));
    }
}

#[test]
fn spell_permission_captures_the_exact_provider_and_caps_chosen_x() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let source = game.object_ref(provider);
    let second_provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let second_source = game.object_ref(second_provider);
    let hydra = put(&mut game, player, "Wildwood Scourge", Zone::Graveyard);
    let forest = put(&mut game, player, "Forest", Zone::Graveyard);
    let before = game.snapshot();
    let cast_hydra = spell(hydra, source);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &cast_hydra)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, cast_hydra);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.observe(player).source_play_uses.is_empty());
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });

    // A mana ability can remove the source during funding. The selected
    // permission remains tied to its original battlefield incarnation.
    game.move_object(provider, Zone::Graveyard);
    pay(&mut game);
    let receipt = game.observe(player).source_play_uses[0];
    assert_eq!(receipt.source, source);
    settle(&mut game);
    let entry = game.object_ref(hydra);
    assert_eq!(game.object_view(hydra).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 2);
    assert_eq!(game.observe(player).temporary_abilities[0].recipient, entry);

    game.move_object(provider, Zone::Battlefield);
    let new_source = game.object_ref(provider);
    assert_ne!(new_source, source);
    for available in [new_source, second_source] {
        assert!(game.legal_actions().contains(&land(forest, available)));
    }
    reject(&mut game, land(forest, source));

    // A queued trigger still gains life when its exact graveyard card has moved.
    game.move_object(hydra, Zone::Graveyard);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(hydra, Zone::Hand);
    let card = game.object_ref(hydra);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_ref(hydra), card);
    assert_eq!(game.object_view(hydra).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 22);

    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert!(indexed.legal_actions().contains(&spell(hydra, source)));
}

#[test]
fn countered_and_fizzled_spells_spend_the_permission_without_leaving_a_grant() {
    let _rules = rules();
    let player = Player::P1;
    for counter in [false, true] {
        let mut game = scenario(player);
        let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let source = game.object_ref(provider);
        let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let forest = put(&mut game, player, "Forest", Zone::Graveyard);
        let card = put(
            &mut game,
            player,
            if counter { "Bear Cub" } else { "Pacifism" },
            Zone::Graveyard,
        );
        act(&mut game, spell(card, source));
        if !counter {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
        }
        pay(&mut game);
        assert_eq!(game.observe(player).source_play_uses.len(), 1);
        assert_eq!(
            game.observe(player).temporary_abilities[0].recipient,
            game.object_ref(card)
        );
        if counter {
            act(&mut game, Action::Pass);
            let response = put(&mut game, player.other(), "Essence Scatter", Zone::Hand);
            cast(&mut game, response, Some(Target::Spell(card)));
        } else {
            game.move_object(target, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        assert!(game.observe(player).temporary_abilities.is_empty());
        reject(&mut game, land(forest, source));
        if counter {
            game.move_object(card, Zone::Battlefield);
            destroy(&mut game, player, card);
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(game.state.players[player.index()].life, 20);

        game.finish_cleanup();
        game.finish_cleanup();
        assert_eq!(game.state.active, player);
        game.state.step = Step::Main1;
        game.state.pending = Pending::Priority;
        game.state.priority = player;
        assert!(game.observe(player).source_play_uses.is_empty());
        assert!(game.legal_actions().contains(&land(forest, source)));
    }
}

#[test]
fn a_face_down_permanent_spell_can_use_the_permanent_permission() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let definition = Card::from_name("Bubble Smuggler").unwrap();
    let card = spawn(&mut game, player, definition, Zone::Graveyard);
    let source = game.object_ref(provider);
    act(
        &mut game,
        Action::AnnounceSourceGraveyardDisguise {
            card,
            source,
            play_kind: PLAY,
        },
    );
    pay(&mut game);
    settle(&mut game);
    let object = game.object_ref(card);
    assert!(game.is_face_down(object));
    assert_eq!(
        game.observe(player).temporary_abilities[0].recipient,
        object
    );

    destroy(&mut game, player, card);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_eq!(game.object_view(card).card, definition);
    assert_eq!(game.state.players[player.index()].life, 22);
}
