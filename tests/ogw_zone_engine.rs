//! A private library transfer and an exact attachment recipient.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const INVERT: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileLibrariesFaceDown(PlayerSet::Controller),
        Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Controller),
    ])],
    ..CardRules::EMPTY
};

#[test]
fn the_whole_controller_library_stays_opaque_and_the_graveyard_becomes_the_new_library() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &INVERT)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let other = game.state.players[p.other().index()].library.clone();
        let enemy = put(&mut game, p.other(), "Divination", Zone::Graveyard);
        let mut old = vec![];
        for name in ["Shock", "Island", "Grizzly Bears"] {
            old.push(put(&mut game, p, name, Zone::Graveyard));
        }
        put(&mut game, p, "Swamp", Zone::Library);
        let hidden = game.state.players[p.index()].library.clone();
        let source = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        game.move_object(source, Zone::Exile);
        act(&mut game, Action::Pass);
        let saved = game.snapshot();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        indexed
            .apply_index(p.other(), game.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        assert_eq!(game.state.players[p.other().index()].library, other);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        let mut actual = game.state.players[p.index()].library.to_vec();
        actual.sort_unstable();
        old.sort_unstable();
        assert_eq!(actual, old);
        for viewer in [p, p.other()] {
            let evidence = game.observe(viewer);
            assert!(evidence.last_library_reveal.is_none());
            assert!(evidence.known_library_top.iter().all(Option::is_none));
            for &id in hidden.iter() {
                let object = game.object_ref(id);
                assert_eq!(game.object_view(id).zone, Zone::Exile);
                assert!(game.exiled_face_down(object));
                assert!(!game.can_view_hideaway(viewer, object));
                assert!(evidence.objects.iter().all(|o| o.id != id));
                assert!(
                    evidence
                        .exile_permissions
                        .iter()
                        .all(|e| e.object != object)
                );
            }
        }
    }
}

#[test]
fn a_prevented_exile_stays_in_the_library_and_an_empty_graveyard_is_legal() {
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }
    let _clear = Clear;
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &INVERT)]);
    let p = Player::P0;
    for prevented in [false, true] {
        let mut game = scenario(p);
        let top = game.top_library_card(p).unwrap();
        let before = game.object_ref(top);
        zone_replacements::TEST_PREVENT_ZONE_MOVE
            .with(|slot| slot.set(prevented.then_some(before)));
        let source = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert!(game.outcome().is_none());
        assert_eq!(
            game.state.players[p.index()].library.len(),
            usize::from(prevented)
        );
        if prevented {
            assert_eq!(game.top_library_card(p), Some(top));
            assert_eq!(game.object_ref(top), before);
            assert!(!game.exiled_face_down(before));
        }
    }
}

#[test]
fn equipment_targets_are_rechecked_and_the_untargeted_source_must_still_exist() {
    const BEARER: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        activated: &[ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::ZERO),
                TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(ARTIFACT_KIND),
                    predicate: &TargetPredicate::Subtype("Equipment"),
                })),
                &[Instruction::AttachTargetEquipmentToSource],
            )
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &BEARER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let donor = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, p, "Bonesplitter", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Bonesplitter", Zone::Battlefield);
    let artifact = put(&mut game, p, "Hedron Archive", Zone::Battlefield);
    let before = game.object_ref(donor);
    assert!(game.attach_equipment(game.object_ref(equipment), before));
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.step = Step::BeginCombat;
    reject(&mut game, activate.clone());
    game.state.step = Step::Main1;
    game.state.objects[source as usize].summoning_sick = true;
    act(&mut game, activate);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, target(foreign));
    reject(&mut game, target(artifact));
    act(&mut game, target(equipment));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let mut blink = game.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.object_view(equipment).attached_to, Some(before));
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(equipment), p.other());
    settle(&mut stolen);
    assert_eq!(stolen.object_view(equipment).attached_to, Some(before));
    settle(&mut game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(source))
    );
    assert_eq!(stats(&game, source), (5, 2));
    assert_eq!(stats(&game, donor), (2, 2));
}
