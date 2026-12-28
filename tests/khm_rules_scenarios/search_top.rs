use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PLAYER: TargetPlan = one(TargetRule::Player {
    opponent_only: false,
});
const TOP: CardRules = CardRules {
    effect: Effect::Spell(
        PLAYER,
        &[Instruction::SearchFor {
            player: PlayerSet::Targeted,
            required: true,
            spec: SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Top,
                tapped: false,
                reveal: false,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        PLAYER,
        &[Instruction::Draw(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    ),
    ..CardRules::EMPTY
};
const CONTROL: CardRules = CardRules {
    effect: Effect::Spell(PLAYER, &[Instruction::ControlTargetPlayerNextCombat]),
    ..CardRules::EMPTY
};

fn known(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|card| card.object)
}
fn choose_top(game: &mut Game, id: CardId) {
    act(game, Action::ChooseSearch { card: id });
    let actor = game.actor().unwrap();
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::FinishSearch)
        .unwrap();
    let mut restored = game.clone();
    restored.apply_index(actor, game.revision(), index).unwrap();
    act(game, Action::FinishSearch);
    assert_eq!(restored.snapshot(), game.snapshot());
    restored.restore(&checkpoint).unwrap();
    act(&mut restored, Action::FinishSearch);
    assert_eq!(restored.snapshot(), game.snapshot());
}
fn reach(game: &mut Game, target: Player, step: Step) {
    for _ in 0..90 {
        if game.state.active == target
            && game.state.step == step
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach {step:?}");
}

#[test]
fn the_targeted_searcher_remembers_their_unrevealed_choice_until_the_next_draw() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &TOP), (opt, &DRAW)]);
    let caster = Player::P0;
    for owner in [caster, caster.other()] {
        let mut game = scenario(caster);
        let a = put(&mut game, owner, "Grizzly Bears", Zone::Library);
        let b = put(&mut game, owner, "Hill Giant", Zone::Library);
        let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(owner)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(owner));
        assert_eq!(game.observe(owner).search_choice.unwrap().minimum, 1);
        assert!(game.observe(owner.other()).search_choice.is_none());
        reject(&mut game, Action::FinishSearch);
        for id in [a, b] {
            let mut chosen = game.clone();
            let object = chosen.object_ref(id);
            let mut expected_rng = chosen.state.rng;
            let mut expected_library: Vec<_> = chosen.state.players[owner.index()]
                .library
                .iter()
                .copied()
                .filter(|&card| card != id)
                .collect();
            expected_rng.shuffle(&mut expected_library);
            expected_library.push(id);
            choose_top(&mut chosen, id);
            assert_eq!(chosen.state.rng, expected_rng);
            assert_eq!(
                chosen.state.players[owner.index()].library.as_slice(),
                expected_library
            );
            assert_eq!(known(&chosen, owner, owner), Some(object));
            assert_eq!(known(&chosen, owner.other(), owner), None);
            assert!(
                chosen
                    .observe(owner.other())
                    .revealed_search_cards
                    .is_empty()
            );
            let draw = spawn(&mut chosen, caster, opt, Zone::Hand);
            cast(&mut chosen, draw, Some(Target::Player(owner)));
            settle(&mut chosen);
            assert_eq!(chosen.object_view(id).zone, Zone::Hand);
            assert_eq!(known(&chosen, owner, owner), None);
        }
    }
}

#[test]
fn the_player_who_controlled_the_search_keeps_their_knowledge_after_control_ends() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TOP), (Card::Divination, &CONTROL)]);
    let controller = Player::P0;
    let owner = controller.other();
    let mut game = scenario(controller);
    let wanted = put(&mut game, owner, "Hill Giant", Zone::Library);
    put(&mut game, owner, "Forest", Zone::Library);
    let control = spawn(&mut game, controller, Card::Divination, Zone::Hand);
    cast(&mut game, control, Some(Target::Player(owner)));
    settle(&mut game);
    reach(&mut game, owner, Step::BeginCombat);
    assert_eq!(game.actor(), Some(controller));
    assert_eq!(game.semantic_actor(), Some(owner));
    let tutor = spawn(&mut game, owner, Card::Shock, Zone::Hand);
    game.state.players[owner.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, tutor, Some(Target::Player(owner)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.semantic_actor(), Some(owner));
    assert_eq!(game.actor(), Some(controller));
    choose_top(&mut game, wanted);
    reach(&mut game, owner, Step::Main2);
    assert_eq!(game.actor(), Some(owner));
    assert_eq!(known(&game, owner, owner), Some(game.object_ref(wanted)));
    let seen = game.observe(controller).known_library_top[owner.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (
            RevealedLibraryCard::FACE_ONLY,
            game.object_view(wanted).card
        )
    );
}

const PAIRED_TOP_TARGETS: TargetPlan = TargetPlan::Single(TargetSpec {
    rule: TargetRule::Player {
        opponent_only: false,
    },
    min: 2,
    max: 2,
});
const PAIRED_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        PAIRED_TOP_TARGETS,
        &[Instruction::EachTargetedPlayerSearchesToTop],
    ),
    ..CardRules::EMPTY
};

#[test]
fn paired_top_searches_finish_privately_in_apnap_order_before_either_shuffle() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &PAIRED_TOP)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut game = scenario(active);
        let first = put(&mut game, active, "Hill Giant", Zone::Library);
        put(&mut game, active, "Grizzly Bears", Zone::Library);
        put(&mut game, active, "Forest", Zone::Library);
        let second = put(&mut game, other, "Bear Cub", Zone::Library);
        put(&mut game, other, "Island", Zone::Library);
        put(&mut game, other, "Mountain", Zone::Library);

        let source = spawn(&mut game, active, Card::Shock, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        let target = |p| Action::ChooseTarget {
            target: Target::Player(p),
        };
        act(&mut game, target(other));
        reject(&mut game, target(other));
        reject(&mut game, Action::FinishTargets);
        act(&mut game, target(active));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        let mut single = game.clone();
        let mut empty = game.clone();

        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(active));
        assert_eq!(game.observe(active).search_choice.unwrap().minimum, 1);
        assert!(game.observe(other).search_choice.is_none());
        reject(&mut game, Action::FinishSearch);
        reject(&mut game, Action::ChooseSearch { card: second });

        let untouched = game.state.players[active.index()].library.clone();
        let mut expected_rng = game.state.rng;
        choose_top(&mut game, first);
        assert_eq!(game.actor(), Some(other));
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(game.state.players[active.index()].library, untouched);
        assert_eq!(known(&game, active, active), None);
        assert_eq!(
            game.observe(active)
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap()[active.index()],
            Some(game.object_ref(first))
        );
        assert_eq!(
            game.observe(other)
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap(),
            [None; 2]
        );
        assert!(game.observe(active).search_choice.is_none());
        assert_eq!(game.observe(other).search_choice.unwrap().minimum, 1);
        reject(&mut game, Action::FinishSearch);
        reject(&mut game, Action::ChooseSearch { card: first });

        let expected = [(active, first), (other, second)].map(|(p, selected)| {
            let mut rest: Vec<_> = game.state.players[p.index()]
                .library
                .iter()
                .copied()
                .filter(|&card| card != selected)
                .collect();
            expected_rng.shuffle(&mut rest);
            rest.push(selected);
            rest
        });
        choose_top(&mut game, second);
        assert!(game.state.resolving.is_none());
        assert_eq!(game.state.rng, expected_rng);
        for ((p, selected), expected) in
            [(active, first), (other, second)].into_iter().zip(expected)
        {
            assert_eq!(game.state.players[p.index()].library.as_slice(), expected);
            assert_eq!(known(&game, p, p), Some(game.object_ref(selected)));
            assert_eq!(known(&game, p.other(), p), None);
            assert!(game.observe(p).revealed_search_cards.is_empty());
        }

        // The opposing target became illegal after announcement. The caster
        // still searches, while the opponent's exact order and knowledge stand.
        single.state.players[other.index()].hexproof_until_end_turn = true;
        let untouched = single.state.players[other.index()].library.clone();
        act(&mut single, Action::Pass);
        act(&mut single, Action::Pass);
        choose_top(&mut single, first);
        assert!(single.state.resolving.is_none());
        assert_eq!(single.state.players[other.index()].library, untouched);
        assert_eq!(
            known(&single, active, active),
            Some(single.object_ref(first))
        );
        assert_eq!(known(&single, other, other), None);

        // An empty library changes the required count to zero and still
        // proceeds to the remaining target's private search.
        for id in empty.state.players[active.index()].library.clone() {
            empty.move_object(id, Zone::Graveyard);
        }
        act(&mut empty, Action::Pass);
        act(&mut empty, Action::Pass);
        assert_eq!(empty.actor(), Some(active));
        assert_eq!(empty.observe(active).search_choice.unwrap().minimum, 0);
        assert!(
            empty
                .legal_actions()
                .iter()
                .all(|action| !matches!(action, Action::ChooseSearch { .. }))
        );
        act(&mut empty, Action::FinishSearch);
        assert_eq!(empty.actor(), Some(other));
        choose_top(&mut empty, second);
        assert!(empty.state.resolving.is_none());
        assert_eq!(known(&empty, other, other), Some(empty.object_ref(second)));
    }
}
