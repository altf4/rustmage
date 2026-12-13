use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LEARN: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Learn]),
    ..CardRules::EMPTY
};
const RETURN: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ReturnFromGraveyardInsteadOfLearn],
}];
const RECURRING: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: RETURN,
    extras: &CardExtras {
        static_ability_groups: RETURN,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::Learn],
    }],
    ..CardRules::EMPTY
};

fn learn_choice(game: &mut Game, owner: Player) {
    let spell = put(game, owner, "Divination", Zone::Hand);
    cast(game, spell, None);
    for _ in 0..6 {
        if game.observe(owner).decision == "learn" {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("learn choice did not open");
}

fn sideboard(player: Player, cards: Vec<Card>) -> Game {
    let mut pools = [Vec::new(), Vec::new()];
    pools[player.index()] = cards;
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
            seed: 446,
            starting_player: player,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools,
        },
    )
    .unwrap();
    let mut game = scenario(player);
    game.state.outside_game = configured.state.outside_game;
    game
}

#[test]
fn a_graveyard_replacement_remains_legal_with_battlefield_ability_layers_active() {
    let phoenix = Card::from_name("Aven Interrupter").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::Divination, &LEARN), (phoenix, &RECURRING)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let recipient = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let shield = put(&mut game, p, "Beaming Defiance", Zone::Hand);
    let recurring = spawn(&mut game, p, phoenix, Zone::Graveyard);
    let foreign = spawn(&mut game, p.other(), phoenix, Zone::Graveyard);
    cast(&mut game, shield, Some(Target::Card(recipient)));
    settle(&mut game);
    assert!(
        game.object_view(recipient)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
    learn_choice(&mut game, p);
    let foreign_object = game.object_ref(foreign);
    reject(
        &mut game,
        Action::SelectGraveyardReturn {
            object: foreign_object,
        },
    );
    let action = Action::SelectGraveyardReturn {
        object: game.object_ref(recurring),
    };
    let mut indexed = game.clone();
    let legal = indexed
        .legal_actions()
        .iter()
        .position(|choice| choice == &action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), legal).unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.on_battlefield(recurring));
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn learn_reveals_only_the_chosen_lesson_and_replays_each_owned_option() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &LEARN)]);
    let lesson = Card::from_name("Airbending Lesson").unwrap();
    for owner in [Player::P0, Player::P1] {
        let mut game = sideboard(owner, vec![Card::Shock, lesson, lesson]);
        let discard = put(&mut game, owner, "Swamp", Zone::Hand);
        let other = put(&mut game, owner.other(), "Mountain", Zone::Hand);
        let top = put(&mut game, owner, "Island", Zone::Library);
        learn_choice(&mut game, owner);
        assert!(
            game.observe(owner.other())
                .outside_choice
                .unwrap()
                .pool
                .is_none()
        );
        reject(&mut game, Action::ChooseOutsideCard { index: 0 });
        reject(&mut game, Action::Discard { card: other });
        let root = game.snapshot();
        for action in [
            Action::DeclineOutsideCards,
            Action::Discard { card: discard },
            Action::ChooseOutsideCard { index: 1 },
            Action::ChooseOutsideCard { index: 2 },
        ] {
            game.restore(&root).unwrap();
            let mut indexed = game.clone();
            let index = indexed
                .legal_actions()
                .iter()
                .position(|a| a == &action)
                .unwrap();
            indexed
                .apply_index(owner, indexed.revision(), index)
                .unwrap();
            act(&mut game, action.clone());
            assert_eq!(indexed.snapshot(), game.snapshot());
            settle(&mut game);
            let public = game.observe(owner.other());
            if matches!(action, Action::ChooseOutsideCard { .. }) {
                let learned = public
                    .known_hand
                    .iter()
                    .find(|r| game.state.objects[r.card as usize].card == lesson)
                    .unwrap();
                assert_eq!(game.object_view(learned.card).zone, Zone::Hand);
                assert_eq!(public.sideboard_counts.unwrap()[owner.index()], 2);
                assert_eq!(game.object_view(discard).zone, Zone::Hand);
            } else {
                assert_eq!(public.sideboard_counts.unwrap()[owner.index()], 3);
                let rummaged = matches!(action, Action::Discard { .. });
                assert_eq!(game.object_view(discard).zone == Zone::Graveyard, rummaged);
                assert_eq!(game.object_view(top).zone == Zone::Hand, rummaged);
                assert!(!public.known_hand.contains(&game.object_ref(top)));
            }
        }
    }
}

#[test]
fn the_controller_of_another_players_turn_can_rummage_or_return_one_phoenix() {
    let _fixture =
        fixture_rules::activate(&[(Card::Divination, &LEARN), (Card::HillGiant, &RECURRING)]);
    let player = Player::P1;
    let lesson = Card::from_name("Airbending Lesson").unwrap();
    let mut game = sideboard(player, vec![lesson]);
    let discard = put(&mut game, player, "Swamp", Zone::Hand);
    let first = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let second = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    learn_choice(&mut game, player);
    game.schedule_player_control(player, player.other(), false);
    game.begin_player_control_turn();
    assert_eq!(game.actor(), Some(player.other()));
    assert!(
        game.observe(player.other())
            .outside_choice
            .unwrap()
            .pool
            .is_none()
    );
    reject(&mut game, Action::ChooseOutsideCard { index: 0 });
    let enemy = game.object_ref(enemy);
    reject(&mut game, Action::SelectGraveyardReturn { object: enemy });
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    assert!(
        game.legal_actions()
            .contains(&Action::SelectGraveyardReturn { object: second })
    );
    let mut branch = game.clone();
    act(&mut branch, Action::Discard { card: discard });
    assert_eq!(branch.object_view(discard).zone, Zone::Graveyard);
    act(&mut game, Action::SelectGraveyardReturn { object: first });
    settle(&mut game);
    assert_eq!(game.object_view(first.card).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second.card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    assert!(!game.state.objects[first.card as usize].entered_from_cast_spell);
    assert_eq!(
        game.observe(player).sideboard_counts.unwrap()[player.index()],
        1
    );
}

#[test]
fn replacing_a_revealed_lessons_admission_preserves_knowledge_and_triggers_only_for_actual_exile() {
    const PREVENT: ReplacementSpec = ReplacementSpec::OutsideEntry {
        relation: CastRelation::You,
        from: OutsideEntryEffectDestination::Hand,
        to: OutsideEntryEffectDestination::Prevent,
    };
    const EXILE: ReplacementSpec = ReplacementSpec::OutsideEntry {
        relation: CastRelation::You,
        from: OutsideEntryEffectDestination::Hand,
        to: OutsideEntryEffectDestination::Exile,
    };
    const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::Replacement(0, PREVENT),
            StaticAbilityFragment::Replacement(1, EXILE),
        ],
    }];
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: GROUPS,
        extras: &CardExtras {
            replacement_effects: &[PREVENT, EXILE],
            static_ability_groups: GROUPS,
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::CardsPutIntoExile,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Book,
                amount: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _fixture =
        fixture_rules::activate(&[(Card::Divination, &LEARN), (Card::HillGiant, &PROVIDER)]);
    let p = Player::P0;
    let lesson = Card::from_name("Airbending Lesson").unwrap();
    let mut game = sideboard(p, vec![Card::Shock, lesson]);
    let provider = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let source = game.object_ref(provider);
    learn_choice(&mut game, p);
    act(&mut game, Action::ChooseOutsideCard { index: 1 });
    let root = game.snapshot();
    let view = game.observe(p.other());
    assert_eq!(view.outside_entry_replacement.unwrap().card, lesson);
    assert_eq!(view.known_outside.unwrap()[p.index()], vec![lesson]);
    for ability in [0, 1] {
        game.restore(&root).unwrap();
        act(
            &mut game,
            Action::ChooseOutsideEntryReplacement { source, ability },
        );
        settle(&mut game);
        let public = game.observe(p.other());
        assert_eq!(
            game.counter_count(provider, CounterKind::Book),
            u64::from(ability)
        );
        assert_eq!(
            public.sideboard_counts.unwrap()[p.index()],
            if ability == 1 { 1 } else { 2 }
        );
        assert_eq!(public.known_outside.is_some(), ability == 0);
        assert_eq!(
            public
                .objects
                .iter()
                .any(|o| o.zone == Zone::Exile && o.card == lesson),
            ability == 1
        );
    }
}

#[test]
fn a_graveyard_entry_prohibition_removes_only_the_phoenix_choice() {
    let _fixture =
        fixture_rules::activate(&[(Card::Divination, &LEARN), (Card::HillGiant, &RECURRING)]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p.other(), "Soulless Jailer", Zone::Battlefield);
    let phoenix = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let card = put(&mut game, p, "Mountain", Zone::Hand);
    learn_choice(&mut game, p);
    let object = game.object_ref(phoenix);
    reject(&mut game, Action::SelectGraveyardReturn { object });
    assert!(game.legal_actions().contains(&Action::Discard { card }));
    act(&mut game, Action::DeclineOutsideCards);
    assert_eq!(game.object_view(phoenix).zone, Zone::Graveyard);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
}
