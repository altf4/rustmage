use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const fn spell(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(TargetPlan::NONE, program),
        ..CardRules::EMPTY
    }
}

const LOOK_TWELVE: CardRules = spell(&[
    Instruction::CastLibraryTopFree(12),
    Instruction::BottomLookedLibraryRandom,
]);
const LOOK_FORTY_EIGHT: CardRules = spell(&[
    Instruction::CastLibraryTopFree(48),
    Instruction::BottomLookedLibraryRandom,
]);

fn reach_resolution_casts(game: &mut Game, player: Player) {
    for _ in 0..24 {
        if game.state.pending == (Pending::ResolutionCasts { player }) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::PayCosts { .. }
                    | Action::FinishTargets
            )
        });
    }
    panic!("did not reach the resolution casting offer");
}

#[test]
fn random_cast_remainder_bottom_placement_visits_each_library_row_once() {
    let names = ["Opt", "Consider"].map(|name| Card::from_name(name).unwrap());
    let _rules =
        fixture_rules::activate(&[(names[0], &LOOK_TWELVE), (names[1], &LOOK_FORTY_EIGHT)]);
    let player = Player::P0;
    for (definition, width, depth) in [(names[0], 12, 64), (names[1], 48, 64), (names[1], 48, 192)]
    {
        let mut game = scenario(player);
        for _ in 0..depth {
            put(&mut game, player, "Plains", Zone::Library);
        }
        let untouched = game.state.players[player.index()].library.clone();
        let mut revealed: Vec<_> = (0..width)
            .map(|_| put(&mut game, player, "Forest", Zone::Library))
            .collect();
        let spell = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, spell, None);
        reach_resolution_casts(&mut game, player);

        // The physical bottom order was a shuffle of the top-to-bottom cohort.
        revealed.reverse();
        let mut expected_rng = game.state.rng;
        expected_rng.shuffle(&mut revealed);
        revealed.extend_from_slice(untouched.as_slice());

        Game::take_relation_reads();
        act(&mut game, Action::FinishResolutionCasts);
        let rows = Game::take_relation_reads();
        assert_eq!(
            game.state.players[player.index()].library.as_slice(),
            revealed
        );
        assert!(
            rows <= 8 * (width + depth),
            "{rows} membership rows for {width} random placements and {depth} untouched cards",
        );
    }
}

const REVEAL_ON_CAST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::CastSpellManaValue),
            Instruction::BottomLookedLibraryRandom,
        ],
    }],
    ..CardRules::EMPTY
};

fn reveal_action(game: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastRevealedDuringResolution {
        object: game.object_ref(id),
        face,
    }
}

#[test]
fn public_library_cast_uses_the_countered_spell_value_and_each_proposed_face() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REVEAL_ON_CAST)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, source, Zone::Battlefield);
        let hidden = put(&mut game, player, "Mountain", Zone::Library);
        let adventure = put(&mut game, player, "Bonecrusher Giant", Zone::Library);
        let creature = put(&mut game, player, "Fae of Wishes", Zone::Library);
        let original = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let counter = put(&mut game, player.other(), "Cancel", Zone::Hand);
        cast(&mut game, original, None);
        for _ in 0..4 {
            if game.state.pending == Pending::Priority {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(original)));
        reach_resolution_casts(&mut game, player);
        assert_eq!(game.object_view(original).zone, Zone::Graveyard);

        for viewer in [player, player.other()] {
            let observation = game.observe(viewer);
            let revealed = observation.library_cast_look.unwrap();
            assert!(revealed.public);
            assert_eq!(
                revealed.cards.iter().map(|row| row.id).collect::<Vec<_>>(),
                [creature, adventure],
            );
            assert!(observation.objects.iter().all(|row| row.id != hidden));
        }

        let fae = reveal_action(&game, creature, CastFace::Normal);
        let stomp = reveal_action(&game, adventure, CastFace::Adventure);
        for (object, face) in [
            (hidden, CastFace::Normal),
            (creature, CastFace::Adventure),
            (adventure, CastFace::Normal),
        ] {
            let action = reveal_action(&game, object, face);
            reject(&mut game, action);
        }
        assert!(game.legal_actions().contains(&stomp));
        act(&mut game, fae);
        reach_resolution_casts(&mut game, player);
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().origin,
            Zone::Library,
        );
        reject(&mut game, stomp);
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(game.top_library_card(player), Some(hidden));
        assert_eq!(game.state.players[player.index()].library[0], adventure);
        assert!(game.observe(player.other()).library_cast_look.is_none());
    }
}

const REVEAL_TWELVE: CardRules = spell(&[
    Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::Fixed(12)),
    Instruction::BottomLookedLibraryRandom,
]);
const REVEAL_FORTY_EIGHT: CardRules = spell(&[
    Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::Fixed(48)),
    Instruction::BottomLookedLibraryRandom,
]);

#[test]
fn public_cast_offer_checks_static_origin_restrictions_once_per_visit() {
    let sources = ["Opt", "Consider"].map(|name| Card::from_name(name).unwrap());
    let _rules = fixture_rules::activate(&[
        (sources[0], &REVEAL_TWELVE),
        (sources[1], &REVEAL_FORTY_EIGHT),
    ]);
    let player = Player::P0;
    for (source, revealed, providers) in [
        (sources[0], 12, 32),
        (sources[1], 48, 32),
        (sources[1], 48, 96),
    ] {
        let mut game = scenario(player);
        for _ in 0..providers {
            put(
                &mut game,
                player.other(),
                "Knight of Dusk's Shadow",
                Zone::Battlefield,
            );
        }
        for _ in 0..revealed {
            put(&mut game, player, "Llanowar Elves", Zone::Library);
        }
        assert_eq!(game.state.static_sources.len(), providers);
        let trigger = spawn(&mut game, player, source, Zone::Hand);
        cast(&mut game, trigger, None);
        reach_resolution_casts(&mut game, player);

        Game::take_relation_reads();
        assert_eq!(offers_count(&game), revealed);
        let rows = Game::take_relation_reads();
        assert!(
            rows <= 14 * (providers + revealed),
            "{rows} restriction rows for {revealed} exact options and {providers} unrelated providers",
        );

        let source = put(
            &mut game,
            player.other(),
            "Drannith Magistrate",
            Zone::Battlefield,
        );
        assert_eq!(offers_count(&game), 0);
        game.move_object(source, Zone::Graveyard);
        assert_eq!(offers_count(&game), revealed);
    }
}

fn offers_count(game: &Game) -> usize {
    game.legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::CastRevealedDuringResolution { .. }))
        .count()
}

#[test]
fn casting_offer_reuses_exact_other_controlled_linked_name_facts() {
    let source = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REVEAL_FORTY_EIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let providers = 64;
    let revealed = 48;
    for _ in 0..providers {
        let provider = put(
            &mut game,
            player.other(),
            "Ashiok's Erasure",
            Zone::Battlefield,
        );
        let exile = put(&mut game, player, "Mountain", Zone::Exile);
        game.link_exile_to_ability(game.object_ref(provider), None, game.object_ref(exile));
    }
    let blocking = put(
        &mut game,
        player.other(),
        "Ashiok's Erasure",
        Zone::Battlefield,
    );
    let blocked_name = put(&mut game, player, "Llanowar Elves", Zone::Exile);
    game.link_exile_to_ability(
        game.object_ref(blocking),
        None,
        game.object_ref(blocked_name),
    );
    for _ in 0..(revealed - 1) {
        put(&mut game, player, "Savannah Lions", Zone::Library);
    }
    let restricted = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let trigger = spawn(&mut game, player, source, Zone::Hand);
    cast(&mut game, trigger, None);
    reach_resolution_casts(&mut game, player);

    Game::take_relation_reads();
    assert_eq!(offers_count(&game), revealed - 1);
    let rows = Game::take_relation_reads();
    assert!(
        rows <= 12 * (providers + revealed),
        "{rows} linked-name and static rows for {revealed} spell faces and {providers} unrelated links",
    );
    let action = reveal_action(&game, restricted, CastFace::Normal);
    reject(&mut game, action.clone());
    game.move_object(blocked_name, Zone::Graveyard);
    game.move_object(blocked_name, Zone::Exile);
    assert!(game.legal_actions().contains(&action));
}
