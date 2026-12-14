use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::RevealHandDiscardAtLeast { minimum: 3 }],
    ),
    ..CardRules::EMPTY
};

const LOOK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 6,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::SharesSourceCreatureType,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    }],
    ..CardRules::EMPTY
};

const CHANGE_TYPE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Bear"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn mandatory_minimum_discard_reveals_every_card_and_uses_the_hand_faces() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISCARD)]);
    for p in [Player::P0, Player::P1] {
        for has_candidate in [false, true] {
            let mut game = scenario(p);
            let low = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Hand);
            let modal = put(&mut game, p.other(), "Valki, God of Lies", Zone::Hand);
            let minimum =
                has_candidate.then(|| spawn(&mut game, p.other(), Card::Divination, Zone::Hand));
            let high =
                has_candidate.then(|| spawn(&mut game, p.other(), Card::HillGiant, Zone::Hand));
            let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
            assert!(!game.observe(p).known_hand.contains(&game.object_ref(low)));
            cast(&mut game, spell, Some(Target::Player(p.other())));
            pass_pair(&mut game);
            for id in [Some(low), Some(modal), minimum, high]
                .into_iter()
                .flatten()
            {
                assert!(game.observe(p).known_hand.contains(&game.object_ref(id)));
            }
            assert_eq!(
                matches!(game.state.pending, Pending::RevealedDiscard { .. }),
                has_candidate
            );
            if let Some(minimum) = minimum {
                for id in [low, modal] {
                    let action = Action::ChooseRevealedDiscard {
                        object: game.object_ref(id),
                    };
                    reject(&mut game, action);
                }
                let action = Action::ChooseRevealedDiscard {
                    object: game.object_ref(minimum),
                };
                act(&mut game, action);
                assert_eq!(game.object_view(minimum).zone, Zone::Graveyard);
                assert_eq!(game.object_view(high.unwrap()).zone, Zone::Hand);
            }
        }
    }
}

#[test]
fn public_library_choice_uses_the_source_types_live_or_at_exact_departure() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LOOK), (opt, &CHANGE_TYPE)]);
    let p = Player::P0;
    for departed in [false, true] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
        let old_match = spawn(&mut game, p, Card::HillGiant, Zone::Library);
        let next_match = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
        let unrelated = spawn(&mut game, p, Card::LlanowarElves, Zone::Library);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        let change = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, change, Some(Target::Card(source)));
        pass_pair(&mut game);
        if departed {
            game.move_object(source, Zone::Exile);
        }
        pass_pair(&mut game);
        let public = game.observe(p.other()).library_selection.unwrap();
        assert_eq!(public.remaining.len(), 6);
        assert!(public.remaining.iter().any(|view| view.id == unrelated));
        assert_eq!(
            game.observe(p).library_selection.unwrap().candidates,
            [game.object_ref(next_match)]
        );
        reject(&mut game, Action::SelectLibrary { card: old_match });
        let checkpoint = game.snapshot();
        let action = Action::SelectLibrary { card: next_match };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
            act(&mut indexed, Action::FinishLibrarySelection);
        }
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.object_view(next_match).zone, Zone::Hand);
        assert_eq!(game.object_view(old_match).zone, Zone::Library);
    }
}

const RETURN_LANDS: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnUpToPermanentsToHand { maximum: 2 },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 2,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn choosing_zero_one_or_two_lands_uses_exact_control_and_returns_to_each_owner() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN_LANDS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let creature = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let land = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let third = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let borrowed = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
    let foreign = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
    game.record_control(game.object_ref(borrowed), p, None);
    cast(&mut game, creature, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut none = game.clone();
    act(&mut none, Action::FinishEffectChoice);
    assert_eq!(none.object_view(borrowed).zone, Zone::Battlefield);
    assert_eq!(none.object_view(land).zone, Zone::Battlefield);

    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(foreign),
    };
    reject(&mut game, wrong);
    let choice = Action::ChooseEffectObject {
        object: game.object_ref(borrowed),
    };
    act(&mut game, choice.clone());
    reject(&mut game, choice);
    let mut one = game.clone();
    act(&mut one, Action::FinishEffectChoice);
    assert_eq!(one.object_view(land).zone, Zone::Battlefield);
    assert_eq!(one.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(one.object_view(borrowed).owner, p.other());

    let choice = Action::ChooseEffectObject {
        object: game.object_ref(land),
    };
    act(&mut game, choice);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(third).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Battlefield);
}
