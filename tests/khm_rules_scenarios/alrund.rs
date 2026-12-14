//! Live hand and foretell counts, and a public card type followed by a private bottom order.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SCALE: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::Sum(&[
        StatValue::ControllerHandSize,
        StatValue::ControllerForetoldCards,
    ]),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const BODY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, SCALE)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[SCALE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FORETELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const CHOOSE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseCardType,
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 2,
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::ResolutionChosenCardType,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(2),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

fn until(g: &mut Game, predicate: impl Fn(&Game) -> bool) {
    for _ in 0..100 {
        if predicate(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("expected decision not reached");
}

#[test]
fn a_forecast_preserves_size_while_in_exile_only_for_its_owner_and_an_ordinary_exile_does_not() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &BODY),
        (opt, &FORETELL),
        (Card::Divination, &STEAL),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let body = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, p, "Opt", Zone::Hand);
    let plotted = put(&mut g, p, "Loan Shark", Zone::Hand);
    put(&mut g, p, "Plains", Zone::Hand);
    put(&mut g, q, "Island", Zone::Hand);
    put(&mut g, q, "Mountain", Zone::Hand);
    let theft = put(&mut g, q, "Divination", Zone::Hand);
    let opposing = put(&mut g, q, "Opt", Zone::Hand);
    assert_eq!(stats(&g, body), (4, 4));
    let from_hand = Action::AnnounceForetell {
        object: g.object_ref(card),
    };
    act(&mut g, from_hand);
    choose(&mut g, |a| matches!(a, Action::PayForetell { .. }));
    assert_eq!(stats(&g, body), (4, 4));
    act(&mut g, Action::AnnouncePlot { card: plotted });
    choose(&mut g, |a| matches!(a, Action::PayPlot { .. }));
    assert_eq!(stats(&g, body), (3, 3));
    until(&mut g, |g| {
        g.state.active == q && g.state.step == Step::Main1 && g.actor() == Some(q)
    });
    g.state.players[q.index()].mana = [8; 6];
    let from_hand = Action::AnnounceForetell {
        object: g.object_ref(opposing),
    };
    act(&mut g, from_hand);
    choose(&mut g, |a| matches!(a, Action::PayForetell { .. }));
    assert_eq!(stats(&g, body), (3, 3));
    let mut changed = g.clone();
    cast(&mut changed, theft, Some(Target::Card(body)));
    settle(&mut changed);
    assert_eq!(changed.object_view(body).controller, q);
    // Three cards in the new controller's hand and their one actual foretell.
    assert_eq!(stats(&changed, body), (5, 5));
    act(&mut g, Action::Pass);
    let from_exile = Action::AnnounceForetold {
        object: g.object_ref(card),
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    act(&mut g, from_exile);
    pay(&mut g);
    assert_eq!(stats(&g, body), (2, 2));
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

fn choose_type(g: &mut Game, p: Player, kind: CardTypeChoice) {
    let action = Action::ChooseResolutionCardType { card_type: kind };
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
}

#[test]
fn the_controller_publicly_names_a_type_before_the_reveal_and_keeps_every_multitype_match() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &CHOOSE)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let creature = put(&mut g, p, "Solemn Simulacrum", Zone::Library);
    let instant = put(&mut g, p, "Nameless Inversion", Zone::Library);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCardType { .. })
    });
    for viewer in [p, q] {
        let view = g.observe(viewer);
        assert!(view.library_selection.is_none());
        assert!(view.resolution_card_type.is_none());
        assert!(
            !view
                .objects
                .iter()
                .any(|o| o.id == creature || o.id == instant)
        );
    }
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseResolutionCardType { .. }))
            .count(),
        15
    );
    let saved = g.snapshot();
    for (kind, selected, left) in [
        (CardTypeChoice::Creature, creature, instant),
        (
            CardTypeChoice::Noncreature(NoncreatureCardType::Artifact),
            creature,
            instant,
        ),
        (
            CardTypeChoice::Noncreature(NoncreatureCardType::Kindred),
            instant,
            creature,
        ),
        (
            CardTypeChoice::Noncreature(NoncreatureCardType::Instant),
            instant,
            creature,
        ),
    ] {
        choose_type(&mut g, p, kind);
        for viewer in [p, q] {
            let view = g.observe(viewer);
            assert_eq!(view.resolution_card_type, Some(kind));
            let reveal = view.library_selection.unwrap();
            assert!(reveal.public);
            assert_eq!(
                reveal.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
                [instant, creature]
            );
        }
        reject(&mut g, Action::SelectLibrary { card: left });
        reject(&mut g, Action::FinishLibrarySelection);
        act(&mut g, Action::SelectLibrary { card: selected });
        act(&mut g, Action::FinishLibrarySelection);
        act(&mut g, Action::OrderLibraryBottom { card: left });
        assert_eq!(g.object_view(selected).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].library[0], left);
        assert!(g.observe(q).known_hand.contains(&g.object_ref(selected)));
        g.restore(&saved).unwrap();
    }
    let miss = CardTypeChoice::Noncreature(NoncreatureCardType::Battle);
    choose_type(&mut g, p, miss);
    let mut alternate = g.clone();
    act(&mut g, Action::OrderLibraryBottom { card: instant });
    act(
        &mut alternate,
        Action::OrderLibraryBottom { card: creature },
    );
    let remaining = |g: &Game| {
        let reveal = g.observe(q).library_selection.unwrap();
        assert!(reveal.bottom.is_empty() && reveal.candidates.is_empty());
        reveal.remaining.iter().map(|o| o.id).collect::<Vec<_>>()
    };
    assert_eq!(remaining(&g), [instant, creature]);
    assert_eq!(remaining(&alternate), [instant, creature]);
    assert_eq!(
        g.observe(p).library_selection.unwrap().bottom[0].id,
        instant
    );
    act(&mut g, Action::OrderLibraryBottom { card: creature });
    act(&mut alternate, Action::OrderLibraryBottom { card: instant });
    assert_eq!(
        &g.state.players[p.index()].library[..2],
        &[creature, instant]
    );
    assert_eq!(
        &alternate.state.players[p.index()].library[..2],
        &[instant, creature]
    );
}

#[test]
fn the_end_step_type_choice_uses_front_faces_and_live_library_type_grants() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &CHOOSE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    put(&mut game, p, "Encroaching Mycosynth", Zone::Battlefield);
    let virtue = put(
        &mut game,
        p,
        "Virtue of Persistence // Locthwain Scorn",
        Zone::Library,
    );
    let origins = put(
        &mut game,
        p,
        "Esper Origins // Summon: Esper Maduin",
        Zone::Library,
    );
    until(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionCardType { .. })
    });
    let saved = game.snapshot();
    for (kind, selected, other) in [
        (NoncreatureCardType::Sorcery, origins, virtue),
        (NoncreatureCardType::Enchantment, virtue, origins),
        (NoncreatureCardType::Artifact, virtue, origins),
    ] {
        choose_type(&mut game, p, CardTypeChoice::Noncreature(kind));
        reject(&mut game, Action::SelectLibrary { card: other });
        act(&mut game, Action::SelectLibrary { card: selected });
        act(&mut game, Action::FinishLibrarySelection);
        act(&mut game, Action::OrderLibraryBottom { card: other });
        assert_eq!(game.object_view(selected).zone, Zone::Hand);
        assert!(
            game.observe(p.other())
                .known_hand
                .contains(&game.object_ref(selected))
        );
        assert_eq!(game.object_view(other).zone, Zone::Library);
        game.restore(&saved).unwrap();
    }
}

#[test]
fn the_end_step_trigger_still_takes_both_matching_lands_after_its_source_leaves() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &CHOOSE)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let leave = put(&mut g, q, "Unsummon", Zone::Hand);
    let first = put(&mut g, p, "Island", Zone::Library);
    let second = put(&mut g, p, "Plains", Zone::Library);
    until(&mut g, |g| {
        g.state.step == Step::End && !g.state.stack.is_empty() && g.actor() == Some(q)
    });
    g.state.players[q.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, leave, Some(Target::Card(source)));
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCardType { .. })
    });
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    choose_type(
        &mut g,
        p,
        CardTypeChoice::Noncreature(NoncreatureCardType::Land),
    );
    act(&mut g, Action::SelectLibrary { card: second });
    reject(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::SelectLibrary { card: first });
    act(&mut g, Action::FinishLibrarySelection);
    for land in [first, second] {
        assert_eq!(g.object_view(land).zone, Zone::Hand);
        assert!(g.observe(q).known_hand.contains(&g.object_ref(land)));
    }
}
