use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinkedFaceDownLook,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    tokens: Some(false),
                    other: false,
                    subtype: None,
                    nonland: false,
                    source_only: false,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 4,
                    colored: [0, 2, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::TransformSource,
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileFreeOnceOnOwnTurn],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileControllerLibraryTopLinkedFaceDownLook(1)],
    }],
    ..CardRules::EMPTY
};
fn free(card: CardId, source: ObjectRef) -> Action {
    Action::AnnounceLinkedFree {
        card,
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}
#[test]
fn hidden_hand_and_upkeep_exile_share_a_single_exact_land_or_spell_use_through_transform() {
    let p = Player::P0;
    let front = Card::GrizzlyBears;
    let back = Card::from_name("Anthem of Champions").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &BACK)]);
    rules.pair_faces(front, back);
    let mut g = scenario(p);
    let id = spawn(&mut g, p, front, Zone::Battlefield);
    let source = g.object_ref(id);
    let card = spawn(&mut g, p, Card::Divination, Zone::Library);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert!(g.observe(p.other()).effect_choice.is_none());
    let object = g.object_ref(card);
    act(&mut g, Action::SelectResolutionExile { object });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.can_view_hideaway(p, decline.object_ref(card)));
    reject(&mut decline, free(card, source));
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.state.objects[id as usize].card, back);
    g.state.turn += 1;
    let land = g.top_library_card(p).unwrap();
    let view = g.object_view(id);
    assert!(g.queue_trigger(&view, 0));
    g.prepare_triggers();
    settle(&mut g);
    let play = Action::PlayLinkedFreeLand {
        source,
        object: g.object_ref(land),
        face: CastFace::Normal,
    };
    let spell = free(card, source);
    assert_eq!(g.observe(p).linked_exile.len(), 2);
    assert!(g.observe(p.other()).linked_exile.is_empty());
    g.state.step = Step::Upkeep;
    reject(&mut g, play.clone());
    reject(&mut g, spell.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [0; 6];
    let saved = g.snapshot();
    let mut land_branch = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &play).unwrap();
    land_branch
        .apply_index(p, land_branch.revision(), index)
        .unwrap();
    act(&mut g, play.clone());
    assert_eq!(g.snapshot(), land_branch.snapshot());
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    reject(&mut g, spell.clone());
    g.restore(&saved).unwrap();
    act(&mut g, spell);
    pay(&mut g);
    settle(&mut g);
    reject(&mut g, play.clone());
    g.state.turn += 1;
    assert!(g.legal_actions().contains(&play));
    g.move_object(id, Zone::Hand);
    g.move_object(id, Zone::Battlefield);
    reject(&mut g, play);
    assert!(g.can_view_hideaway(p, g.object_ref(land)));
    assert!(!g.can_view_hideaway(p.other(), g.object_ref(land)));
}

#[test]
fn a_new_controller_uses_an_opaque_pile_marker_before_learning_the_kind_of_play() {
    let p = Player::P0;
    let back = Card::from_name("Anthem of Champions").unwrap();
    let _rules = fixture_rules::activate(&[(back, &BACK)]);
    let mut selections = Vec::new();
    for hidden in [Card::Forest, Card::Divination] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, back, Zone::Battlefield);
        let card = spawn(&mut g, p, hidden, Zone::Library);
        let view = g.object_view(source);
        assert!(g.queue_trigger(&view, 0));
        g.prepare_triggers();
        settle(&mut g);
        let source = g.object_ref(source);
        g.record_control(source, p.other(), None);
        g.state.active = p.other();
        g.state.priority = p.other();
        assert!(!g.can_view_hideaway(p.other(), g.object_ref(card)));
        let attempts: Vec<_> = g
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::AttemptHiddenLinkedPlay { .. }))
            .collect();
        assert_eq!(attempts.len(), 1);
        selections.push(check_partial_menu(&g, &attempts[0]));
        // With no possible land or spell play, a face-down card cannot be
        // revealed merely by attempting its otherwise opaque marker.
        let mut locked = g.clone();
        locked
            .state
            .roles
            .get_or_insert_default()
            .prohibit_opponent_nonhand_casts[p.index()] = true;
        locked.state.step = Step::Upkeep;
        let marker = attempts[0].clone();
        assert!(!locked.legal_actions().contains(&marker));
        reject(&mut locked, marker.clone());
        assert!(!locked.can_view_hideaway(p.other(), locked.object_ref(card)));
        assert!(locked.can_view_hideaway(p, locked.object_ref(card)));
        locked.state.step = Step::Main1;
        assert!(locked.legal_actions().contains(&marker));
        locked.state.land_played = true;
        assert!(!locked.legal_actions().contains(&marker));
        reject(&mut locked, marker.clone());
        let mut limited = g.clone();
        put(&mut limited, p, "High Noon", Zone::Battlefield);
        limited.state.step = Step::BeginCombat;
        assert!(limited.legal_actions().contains(&marker));
        limited.state.players[p.other().index()].spells_cast_this_turn = 1;
        assert!(!limited.legal_actions().contains(&marker));
        reject(&mut limited, marker);
        assert!(!limited.can_view_hideaway(p.other(), limited.object_ref(card)));
        reject(&mut g, free(card, source));
        act(&mut g, attempts[0].clone());
        reject(&mut g, Action::Pass);
        let object = g.object_ref(card);
        if hidden.is_land() {
            act(
                &mut g,
                Action::PlayLinkedFreeLand {
                    object,
                    source,
                    face: CastFace::Normal,
                },
            );
        } else {
            act(&mut g, free(card, source));
            pay(&mut g);
        }
        assert_eq!(g.observe(p).linked_free_cast_uses.len(), 1);
    }
    assert_eq!(selections[0], selections[1]);
}

#[test]
fn blind_attempts_skip_ineligible_links_without_extra_marker_lookups() {
    let p = Player::P0;
    let back = Card::from_name("Anthem of Champions").unwrap();
    let _rules = fixture_rules::activate(&[(back, &BACK)]);
    for count in [1, 256] {
        let mut g = scenario(p);
        let id = spawn(&mut g, p, back, Zone::Battlefield);
        let source = g.object_ref(id);
        // Links from an acquired ability are skipped before any object or
        // marker lookup. A blind proposal must skip them just as cheaply.
        for _ in 0..count {
            let card = spawn(&mut g, p, Card::Forest, Zone::Exile);
            let object = g.object_ref(card);
            g.record_linked_face_down_pile(object, 0, Some(source));
            g.link_exile_with_cohort(source, None, Some(1), object);
        }
        let card = spawn(&mut g, p, Card::Forest, Zone::Exile);
        let object = g.object_ref(card);
        g.remember_linked_face_down_exile(source, None, object);
        let marker = g.face_down_exile_marker(object).unwrap();
        let attempt = Action::AttemptHiddenLinkedPlay { source, marker };
        let (limit, _) = check_partial_menu(&g, &attempt);
        let ceiling = 1024 + 64 * count;
        assert!(limit <= ceiling, "{limit} units for {count} earlier links");

        let wrong = Action::AttemptHiddenLinkedPlay {
            source,
            marker: g.face_down_exile_links()[0].marker,
        };
        // The visitor must skip the valid but unrelated marker and finish
        // within the allowance even on rejection.
        Game::limit_next_legality_check(ceiling);
        assert_eq!(
            g.check_work(|| g.visit_requested_actions(Some(&wrong), |a| {
                matches!(a, Action::AttemptHiddenLinkedPlay { .. })
            })),
            Some(false)
        );
        reject(&mut g, wrong);
        g.move_object(id, Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        reject(&mut g, attempt);
        assert!(!g.can_view_hideaway(p, object));
    }
}
