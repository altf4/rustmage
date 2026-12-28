//! Resolve the private exile first and authorize only its actual creature spell faces.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SELECT: Instruction = Instruction::SelectLibraryTo(LibrarySelectionEffect {
    spec: LibrarySelectionSpec {
        look: 3,
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Any,
        optional: false,
        reveal: false,
        remainder: LibraryRemainder::BottomAny,
    },
    look: LibraryLook::Fixed(3),
    destination: LibraryPickDestination::ExileFaceDownCastByKind(1),
    public: false,
    maximum_mana_value: None,
});
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[SELECT]),
    ..CardRules::EMPTY
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Creature)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(-2),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[SELECT],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn finalize(game: &mut Game, card: CardId, player: Player) -> ObjectRef {
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(game, Action::FinishLibrarySelection);
    act(game, Action::SelectLibrary { card });
    assert_eq!(game.object_view(card).zone, Zone::Library);
    act(game, Action::FinishLibrarySelection);
    assert!(game.library_selection_view(player).unwrap().ordering);
    assert!(game.observe(player.other()).library_selection.is_none());
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    let exiled = game.object_ref(card);
    assert!(game.exiled_face_down(exiled));
    assert!(game.can_view_hideaway(player, exiled));
    assert!(!game.can_view_hideaway(player.other(), exiled));
    let seen = game.observe(player.other());
    assert!(
        !seen
            .exile_permissions
            .iter()
            .any(|row| row.object == exiled)
    );
    assert!(
        !seen
            .objects
            .iter()
            .any(|view| view.id == card && view.card == game.object_view(card).card)
    );
    exiled
}

#[test]
fn resolving_controller_keeps_private_creature_spell_permission_after_source_control_changes() {
    let source = named("Ajani, Caller of the Pride");
    let _rules = fixture_rules::activate(&[(source, &WALKER)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let walker = spawn(&mut game, other, source, Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 4);
        let source_ref = game.object_ref(walker);
        game.record_control(source_ref, player, None);
        let bottom = put(&mut game, player, "Forest", Zone::Library);
        let above_bottom = put(&mut game, player, "Opt", Zone::Library);
        let creature = put(&mut game, player, "Bonecrusher Giant", Zone::Library);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: walker,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay_if_needed(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.semantic_actor(), Some(player));
        let exact = finalize(&mut game, creature, player);
        let before = game.snapshot();
        let order = Action::OrderLibraryBottom { card: above_bottom };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == order)
            .unwrap();
        act(&mut game, order);
        let raw = game.snapshot();
        game.restore(&before).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        if matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
            act(&mut game, Action::OrderLibraryBottom { card: bottom });
        }
        assert_eq!(
            &game.state.players[player.index()].library[..2],
            &[bottom, above_bottom]
        );
        let name = game.object_view(creature).card;
        let permission = game
            .observe(player)
            .exile_permissions
            .into_iter()
            .find(|row| row.object == exact)
            .unwrap();
        assert_eq!(permission.player, player);
        assert_eq!(permission.expiry, ExilePlayExpiry::WhileExiled);
        assert_eq!(permission.spell_kinds.unwrap().get(), 1);
        reject(&mut game, Action::AnnounceAdventure { card: creature });
        let cast_creature = Action::AnnounceExile { card: creature };
        let main = game.snapshot();
        game.begin_step(Step::End);
        assert!(game.cast_timing_granted(player, exact, name));
        assert!(game.legal_actions().contains(&cast_creature));
        game.record_control(source_ref, other, None);
        assert!(!game.cast_timing_granted(player, exact, name));
        reject(&mut game, cast_creature.clone());
        assert!(game.can_view_hideaway(player, exact));
        assert!(!game.can_view_hideaway(other, exact));

        game.restore(&main).unwrap();
        game.move_object(walker, Zone::Graveyard);
        game.finish_cleanup();
        assert!(game.can_view_hideaway(player, exact));
        assert!(game.can_cast_exiled_face(player, creature, CastFace::Normal, name));
        assert!(!game.can_cast_exiled_face(other, creature, CastFace::Normal, name));
        game.move_object(creature, Zone::Graveyard);
        game.move_object(creature, Zone::Exile);
        assert_ne!(game.object_ref(creature), exact);
        assert!(!game.can_cast_exiled_face(player, creature, CastFace::Normal, name));
    }
}

#[test]
fn noncreatures_can_be_seen_but_only_creature_faces_or_disguise_can_be_cast() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &SPELL)]);
    let player = Player::P1;
    for name in ["Forest", "Tangled Florahedron", "Concealed Weapon"] {
        let mut game = scenario(player);
        let bottom = put(&mut game, player, "Mountain", Zone::Library);
        let next = put(&mut game, player, "Shock", Zone::Library);
        let selected = put(&mut game, player, name, Zone::Library);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let exiled = finalize(&mut game, selected, player);
        act(&mut game, Action::OrderLibraryBottom { card: bottom });
        if matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
            act(&mut game, Action::OrderLibraryBottom { card: next });
        }
        assert!(game.can_view_hideaway(player, exiled));
        assert!(!game.can_play_exiled_land(player, selected));
        reject(&mut game, Action::PlayLand { card: selected });
        reject(&mut game, Action::PlayLandBack { card: selected });
        let paid = Action::AnnounceExile { card: selected };
        match name {
            "Tangled Florahedron" => {
                act(&mut game, paid);
                pay_if_needed(&mut game);
                settle(&mut game);
                assert_eq!(game.object_view(selected).zone, Zone::Battlefield);
            }
            "Concealed Weapon" => {
                reject(&mut game, paid);
                act(&mut game, Action::AnnounceDisguise { card: selected });
                let opaque = game
                    .state
                    .announcing
                    .as_ref()
                    .unwrap()
                    .item
                    .source
                    .unwrap()
                    .id;
                assert_ne!(opaque, selected);
                pay_if_needed(&mut game);
                settle(&mut game);
                assert_eq!(game.object_view(opaque).zone, Zone::Battlefield);
                assert!(game.is_face_down(game.object_ref(opaque)));
            }
            _ => {
                reject(&mut game, paid);
                assert_eq!(game.object_view(selected).zone, Zone::Exile);
            }
        }
    }
}
