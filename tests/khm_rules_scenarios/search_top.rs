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
    effect: Effect::Spell(PLAYER, &[Instruction::Draw(PlayerSet::Targeted, 1)]),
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
