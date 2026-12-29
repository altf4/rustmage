use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn pick(counter: Option<CounterKind>, remainder: LibraryRemainder) -> Instruction {
    Instruction::SelectLibrary(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Any,
            optional: false,
            reveal: false,
            remainder,
        },
        look: LibraryLook::Fixed(3),
        destination: LibraryPickDestination::ExileFaceDownRemember { counter },
        public: false,
        maximum_mana_value: None,
    })
}
const HATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[pick(
            Some(CounterKind::Hatching),
            LibraryRemainder::BottomAny,
        )],
    ),
    ..CardRules::EMPTY
};
const EGG: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Dragon"],
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CastOwnedCounteredExileFree {
            counter: CounterKind::Hatching,
            spell_kinds: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const DISCOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            pick(None, LibraryRemainder::BottomRandom),
            Instruction::CastRememberedExileOrHand {
                spell_kinds: 8,
                maximum_mana_value: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn pick_top(game: &mut Game, spell: CardId, card: CardId) {
    cast(game, spell, None);
    pass_pair(game);
    assert!(
        game.observe(game.actor().unwrap().other())
            .library_selection
            .is_none()
    );
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
    while game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
    {
        choose(game, |a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
}
fn child(game: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: game.object_ref(id),
        face,
    }
}

#[test]
fn a_face_down_cards_counter_is_public_and_its_owner_can_cast_it_when_a_dragon_dies() {
    let player = Player::P1;
    let egg = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &HATCH), (egg, &EGG)]);
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let chapter = spawn(&mut game, player, Card::Divination, Zone::Hand);
    pick_top(&mut game, chapter, creature);
    settle(&mut game);
    let object = game.object_ref(creature);
    for viewer in [player, player.other()] {
        let observation = game.observe(viewer);
        assert_eq!(
            observation.face_down_exile_counters,
            vec![FaceDownExileCountersView {
                marker: 1,
                object: (viewer == player).then_some(object),
                owner: player,
                counters: Counters::of(CounterKind::Hatching, 1)
            }]
        );
        assert_eq!(
            observation.objects.iter().any(|row| row.id == creature),
            viewer == player
        );
    }
    let host = spawn(&mut game, player, egg, Zone::Battlefield);
    let dragon = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Exile);
    game.add_counter(foreign, CounterKind::Hatching, 1);
    let hidden = put(&mut game, player, "Hill Giant", Zone::Exile);
    game.remember_face_down_exile(game.object_ref(hidden), 1 << player.other().index(), None);
    game.add_counter(hidden, CounterKind::Hatching, 1);
    let no_marker = put(&mut game, player, "Hill Giant", Zone::Exile);
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    for victim in [host, dragon] {
        let mut branch = game.clone();
        cast(&mut branch, removal, Some(Target::Card(victim)));
        pass_pair(&mut branch);
        pass_pair(&mut branch);
        for invalid in [foreign, no_marker, hidden] {
            let action = child(&branch, invalid, CastFace::Normal);
            reject(&mut branch, action);
        }
        let action = child(&branch, creature, CastFace::Normal);
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = branch.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut branch, action);
        assert_eq!(branch.snapshot(), indexed.snapshot());
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        if matches!(branch.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut branch, Action::FinishResolutionCasts);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(branch.counter_count(creature, CounterKind::Hatching), 0);
    }
}

#[test]
fn only_an_eligible_instant_face_is_offered_and_an_uncast_card_stays_private_in_hand() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISCOVER)]);
    for (name, face, eligible) in [
        ("Shock", CastFace::Normal, true),
        ("Quick Study", CastFace::Normal, false),
        ("Cease // Desist", CastFace::SplitLeft, true),
        ("Picklock Prankster", CastFace::Adventure, true),
        ("Hill Giant", CastFace::Normal, false),
    ] {
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Library);
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        pick_top(&mut game, spell, card);
        assert!(matches!(
            game.state.pending,
            Pending::ResolutionCasts { .. }
        ));
        assert!(
            !game
                .observe(p.other())
                .objects
                .iter()
                .any(|row| row.id == card)
        );
        assert!(
            game.observe(p.other())
                .resolution_free_casts
                .unwrap()
                .remaining
                .is_empty()
        );
        assert_eq!(
            game.legal_actions().contains(&child(&game, card, face)),
            eligible,
            "{name} on {face:?}"
        );
        if name == "Shock" {
            let mut casting = game.clone();
            let action = child(&casting, card, face);
            act(&mut casting, action);
            act(
                &mut casting,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            if matches!(casting.state.pending, Pending::PayCosts { .. }) {
                pay(&mut casting);
            }
            if matches!(casting.state.pending, Pending::ResolutionCasts { .. }) {
                act(&mut casting, Action::FinishResolutionCasts);
            }
            settle(&mut casting);
            assert_eq!(casting.object_view(card).zone, Zone::Graveyard);
            assert_eq!(casting.state.players[p.other().index()].life, 18);
        }
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            !game
                .observe(p.other())
                .objects
                .iter()
                .any(|row| row.id == card)
        );
    }
}

#[test]
fn a_public_hatching_marker_cannot_identify_a_previously_known_card_after_a_shuffle() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Divination, &HATCH)]);
    let mut game = scenario(player);
    for id in game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Graveyard);
    }
    let candidates =
        ["Hill Giant", "Shivan Dragon"].map(|name| put(&mut game, player, name, Zone::Graveyard));
    let public = game.observe(player.other());
    assert!(
        candidates
            .iter()
            .all(|&id| public.objects.iter().any(|o| o.id == id))
    );
    for id in candidates {
        game.move_object(id, Zone::Library);
    }
    game.shuffle_library_cards(player);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let observations = candidates.map(|id| {
        let mut branch = game.clone();
        pick_top(&mut branch, spell, id);
        settle(&mut branch);
        let mine = branch.observe(player);
        assert_eq!(
            mine.face_down_exile_counters[0].object,
            Some(branch.object_ref(id))
        );
        let theirs = branch.observe(player.other());
        assert!(theirs.face_down_exile_counters[0].object.is_none());
        serde_json::to_value(theirs).unwrap()
    });
    assert_eq!(observations[0], observations[1]);
}
