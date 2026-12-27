use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const FIRST_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RevealFirstDraw { trigger: 0 }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::RevealedFirstDraw,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyRevealedDrawMayCast {
            generic_reduction: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    ..CardRules::EMPTY
};
const DRAW_TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    ..CardRules::EMPTY
};
const DRAW_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn first_actual_draw_after_a_replacement_is_private_and_resumes_its_batch() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &FIRST_DRAW),
        (named("Bear Cub"), &DOUBLE),
        (named("Quick Study"), &DRAW_TWO),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let reveal_source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let doubler = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let draw_spell = put(&mut game, player, "Quick Study", Zone::Hand);
        let second = put(&mut game, player, "Island", Zone::Library);
        let first = put(&mut game, player, "Divination", Zone::Library);
        let replaced = put(&mut game, player, "Swamp", Zone::Library);
        let replacement = game.object_ref(reveal_source);
        game.replace_next_draw_with_top_exile_play(player, replacement);
        cast(&mut game, draw_spell, None);
        pass_pair(&mut game);
        let view = game.observe(player).draw_replacement.unwrap();
        assert_eq!(view.doubling_sources, [game.object_ref(doubler)]);
        assert_eq!(view.exile_sources, [replacement]);
        assert!(game.observe(player).first_draw_reveal.is_none());
        act(
            &mut game,
            Action::ChooseDrawExileReplacement {
                source: replacement,
            },
        );

        let view = game.observe(player).first_draw_reveal.unwrap();
        assert_eq!(view.object, game.object_ref(first));
        assert_eq!(view.card, named("Divination"));
        assert_eq!(view.source, game.object_ref(reveal_source));
        assert!(game.observe(player.other()).first_draw_reveal.is_none());
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == first)
        );
        assert_eq!(game.object_view(replaced).zone, Zone::Exile);
        assert_eq!(game.object_view(second).zone, Zone::Library);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert!(game.state.pending_triggers.is_empty());

        let before = game.snapshot();
        assert_eq!(
            game.apply(player.other(), Action::RevealDrawnCard),
            Err(Error::WrongActor)
        );
        reject(&mut game, Action::RevealMiracle);
        let mut raw = game.clone();
        act(&mut raw, Action::RevealDrawnCard);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::RevealDrawnCard)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(game.snapshot(), before);
        assert_eq!(raw.object_view(second).zone, Zone::Hand);
        assert_eq!(raw.state.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(raw.state.stack.len(), 1);
        assert_eq!(raw.state.stack[0].source.unwrap().object, view.source);
        let event = raw.state.stack[0].event_object.as_ref().unwrap();
        assert_eq!(event.object, view.object);
        assert!(matches!(event.facts, EventObjectFacts::RevealedDraw(_)));
        assert!(
            raw.observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == first)
        );

        act(&mut game, Action::DeclineDrawnCardReveal);
        assert_eq!(game.object_view(second).zone, Zone::Hand);
        assert!(game.state.stack.is_empty());
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == first)
        );
    }
}

#[test]
fn each_reveal_provider_yields_its_own_paid_hand_copy_on_the_opponents_turn() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &FIRST_DRAW),
        (named("Bear Cub"), &FIRST_DRAW),
        (named("Quick Study"), &DRAW_ONE),
    ]);
    let player = Player::P1;
    let mut game = scenario(player.other());
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let another = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let draw_spell = put(&mut game, player, "Quick Study", Zone::Hand);
    let original = put(&mut game, player, "Divination", Zone::Library);
    act(&mut game, Action::Pass);
    cast(&mut game, draw_spell, None);
    pass_pair(&mut game);

    let first = game.observe(player).first_draw_reveal.unwrap();
    act(&mut game, Action::RevealDrawnCard);
    let second = game.observe(player).first_draw_reveal.unwrap();
    assert_eq!(first.object, second.object);
    assert_ne!(first.source, second.source);
    act(&mut game, Action::RevealDrawnCard);
    assert!(matches!(game.state.pending, Pending::OrderTriggers { .. }));
    choose(&mut game, |action| !matches!(action, Action::Concede));
    assert_eq!(game.state.stack.len(), 2);
    assert!(
        game.state
            .stack
            .iter()
            .all(|trigger| matches!(trigger.kind, StackKind::TriggeredAbility { ability: 0 }))
    );
    game.move_object(provider, Zone::Graveyard);
    game.move_object(another, Zone::Graveyard);
    game.move_object(original, Zone::Graveyard);
    assert_ne!(game.object_ref(original), first.object);

    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    pass_pair(&mut game);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(offer.origin, Zone::Hand);
    assert_eq!(offer.paid.unwrap().generic_reduction, 2);
    let copy = offer.remaining[0];
    assert_ne!(copy.card, original);
    assert_eq!(game.object_view(copy.card).card, named("Divination"));
    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(declined.state.stack.len(), 1);
    act(
        &mut game,
        Action::CastRevealedDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.state.stack.len(), 2);
    let cast = game.state.stack[1].cast.unwrap();
    assert_eq!(cast.origin, Zone::Hand);
    assert_eq!(cast.method, CastMethod::Normal);
    assert!(!game.state.stack[1].is_copy);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(game.state.stack.len(), 1);

    // The later trigger remains independent and receives no extra reduction.
    // With no mana available its copy immediately ceases.
    pass_pair(&mut game);
    assert!(game.state.stack.is_empty());
    assert!(game.observe(player).resolution_free_casts.is_none());
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
}

#[test]
fn a_revealed_nonspell_yields_no_trigger_and_does_not_open_a_later_reveal() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let later_spell = put(&mut game, player, "Divination", Zone::Library);
    let land = put(&mut game, player, "Island", Zone::Library);
    game.draw_many_interruptible(player, 2);
    assert_eq!(
        game.observe(player).first_draw_reveal.unwrap().object,
        game.object_ref(land)
    );
    act(&mut game, Action::RevealDrawnCard);
    assert!(game.state.stack.is_empty());
    assert!(game.observe(player).first_draw_reveal.is_none());
    assert!(
        game.observe(player.other())
            .objects
            .iter()
            .any(|o| o.id == land)
    );
    assert!(
        !game
            .observe(player.other())
            .objects
            .iter()
            .any(|o| o.id == later_spell)
    );
    assert_eq!(game.object_view(later_spell).zone, Zone::Hand);
}
