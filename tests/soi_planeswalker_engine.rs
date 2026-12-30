//! Granted tap abilities deal damage from the exact creature, including after departure.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const GRANT: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::SourcePower)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::HASTE,
            )),
            StaticAbilityFragment::ControlledCreatureActivation(0),
        ],
    }],
    ..CardRules::EMPTY
};

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn branch(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

fn activate(source: ObjectRef, grantor: ObjectRef) -> Action {
    Action::AnnounceCreatureGrant {
        source,
        grantor,
        ability: 0,
    }
}

#[test]
fn command_grants_use_the_recipients_power_and_damage_keywords_even_after_departure() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &GRANT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let vampire = put(&mut game, player, "Vampire of the Dire Moon", Zone::Hand);
        cast(&mut game, vampire, None);
        settle(&mut game);
        let enemy = put(
            &mut game,
            player.other(),
            "Gigantosaurus",
            Zone::Battlefield,
        );
        let land = put(&mut game, player, "Mountain", Zone::Battlefield);
        let pump = put(&mut game, player, "Giant Growth", Zone::Hand);
        assert!(game.state.objects[vampire as usize].summoning_sick);
        game.create_emblem(player, EMBLEM);
        let grantor = game
            .observe(player.other())
            .objects
            .into_iter()
            .find(|o| o.card == EMBLEM)
            .unwrap();
        assert_eq!(grantor.zone, Zone::Command);
        let source = game.object_ref(vampire);
        let emblem = game.object_ref(grantor.id);
        assert!(game.keywords(vampire).contains(Keywords::HASTE));
        assert!(!game.keywords(enemy).contains(Keywords::HASTE));
        for invalid in [game.object_ref(enemy), game.object_ref(land), emblem] {
            reject(&mut game, activate(invalid, emblem));
        }
        branch(&mut game, activate(source, emblem));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        target(&mut game, Target::Card(enemy));
        pay_if_needed(&mut game);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.source.unwrap().object, source);
        let provenance = packet.attachment_trigger.as_ref().unwrap();
        assert_eq!((provenance.grantor, provenance.recipient), (emblem, source));
        assert!(game.object_view(vampire).tapped);
        reject(&mut game, activate(source, emblem));
        let mut invalidated = game.clone();
        invalidated.move_object(enemy, Zone::Hand);
        settle(&mut invalidated);
        assert_eq!(invalidated.state.players[player.index()].life, 20);

        cast(&mut game, pump, Some(Target::Card(vampire)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(stats(&game, vampire).0, 4);
        let mut departed = game.clone();
        departed.move_object(vampire, Zone::Exile);
        departed.move_object(vampire, Zone::Battlefield);
        assert_ne!(departed.object_ref(vampire), source);
        assert_eq!(stats(&departed, vampire).0, 1);
        for branch in [&mut game, &mut departed] {
            settle(branch);
            assert_eq!(branch.state.players[player.index()].life, 24);
            assert_eq!(branch.object_view(enemy).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn each_command_grant_projects_a_distinct_action_for_each_fresh_token() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &GRANT)]);
    let player = Player::P0;
    let wolf = Card::from_catalogue_id(5412);
    for (providers, recipients) in [(1, 171), (2, 40), (16, 1)] {
        let mut game = scenario(player);
        let mut emblems = Vec::new();
        for _ in 0..providers {
            let id = game.state.objects.len() as CardId;
            game.create_emblem(player, EMBLEM);
            emblems.push(game.object_ref(id));
        }
        let tokens = game.create_token_batch_capture(player, wolf, recipients, false, None, true);
        let outcomes = emblems.len() * tokens.len();
        Game::limit_next_legality_check(200 * (game.state.objects.len() + outcomes));
        let evaluation = game
            .check_work(|| ability_evaluation::evaluate_abilities(&game))
            .expect("projected grants should scale with objects and grant count");
        let actions = game.legal_actions();
        assert_eq!(
            actions
                .iter()
                .filter(|action| matches!(action, Action::AnnounceCreatureGrant { .. }))
                .count(),
            outcomes
        );
        for token in tokens {
            assert!(
                evaluation.result.objects[token.card as usize]
                    .keywords
                    .contains(Keywords::HASTE)
            );
            for &emblem in &emblems {
                assert!(actions.contains(&activate(token, emblem)));
            }
        }
    }
}

const VARIABLE_LOYALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::RevealTopToHandLoseManaValue(
                PlayerSet::Opponent,
            )],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::damage_amount(AmountValue::ChosenX),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5412),
                amount: AmountValue::Stat(StatValue::HighestLifeTotal),
                tapped: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn loyalty(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn variable_loyalty_includes_zero_and_gains_the_chosen_amount_after_prevention() {
    let definition = Card::from_name("Chandra, Awakened Inferno").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &VARIABLE_LOYALTY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let walker = spawn(&mut game, player, definition, Zone::Hand);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, walker, None);
    settle(&mut game);
    act(&mut game, loyalty(walker, 1));
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 7 });
    for amount in [0, 2, 6] {
        let mut choice = game.clone();
        branch(&mut choice, Action::ChooseSourceCounterAmount { amount });
        reject(
            &mut choice,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        target(&mut choice, Target::Card(victim));
        pay_if_needed(&mut choice);
        assert_eq!(
            choice.counter_count(walker, CounterKind::Loyalty),
            6 - amount
        );
        if amount == 6 {
            assert_eq!(choice.object_view(walker).zone, Zone::Graveyard);
        }
        let mut invalid = choice.clone();
        invalid.move_object(victim, Zone::Exile);
        settle(&mut invalid);
        assert_eq!(invalid.state.players[player.index()].life, 20);
        if amount == 6 {
            choice.add_counter(victim, CounterKind::Shield, 1);
        }
        settle(&mut choice);
        assert_eq!(
            choice.state.players[player.index()].life,
            20 + i128::from(amount)
        );
        assert_eq!(
            choice.object_view(victim).damage,
            if amount == 2 { 2 } else { 0 }
        );
        assert_eq!(choice.counter_count(victim, CounterKind::Shield), 0);
        reject(&mut choice, loyalty(walker, 0));
    }
}

#[test]
fn public_reveal_neither_draws_nor_deals_damage_and_highest_life_is_live() {
    let definition = Card::from_name("Chandra, Awakened Inferno").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &VARIABLE_LOYALTY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = spawn(&mut game, player, definition, Zone::Battlefield);
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 9));
    let mut ultimate = game.clone();
    act(&mut ultimate, loyalty(walker, 2));
    pay_if_needed(&mut ultimate);
    ultimate.state.players[player.other().index()].life = 24;
    settle(&mut ultimate);
    assert_eq!(ultimate.controlled_token_ids(player).count(), 24);

    act(&mut game, loyalty(walker, 0));
    pay_if_needed(&mut game);
    let mut empty = game.clone();
    while let Some(id) = empty.top_library_card(player) {
        empty.move_object(id, Zone::Exile);
    }
    settle(&mut empty);
    assert!(empty.outcome().is_none());
    assert_eq!(empty.state.players[player.other().index()].life, 20);
    let top = put(&mut game, player, "Hill Giant", Zone::Library);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert_eq!(
        game.state.players[player.other().index()].damage_received_this_turn,
        0
    );
    let other = game.observe(player.other());
    let revealed = other.last_library_reveal.unwrap().revealed;
    assert_eq!(revealed.card, Card::HillGiant);
    assert_eq!(revealed.object, RevealedLibraryCard::FACE_ONLY);
    assert!(other.known_hand.contains(&game.object_ref(top)));
}

const FRONT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
                },
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::create_tokens(Card::from_catalogue_id(5412), 1),
                Instruction::TransformSource,
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
const REVERSE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::Any),
            &[Instruction::damage(3), Instruction::TransformSource],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Controller,
                factory: EMBLEM,
            }],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn transforming_walkers_keep_the_same_loyalty_use_and_require_a_legal_damage_target() {
    let front = Card::from_name("Arlinn, the Pack's Hope").unwrap();
    let back = front.other_face().unwrap();
    let _rules = fixture_rules::activate(&[(front, &FRONT), (back, &REVERSE), (EMBLEM, &GRANT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let walker = spawn(&mut game, player, front, Zone::Hand);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, walker, None);
    settle(&mut game);
    let source = game.object_ref(walker);
    for chosen in [false, true] {
        let mut buff = game.clone();
        act(&mut buff, loyalty(walker, 0));
        if chosen {
            target(&mut buff, Target::Card(bear));
        } else {
            act(&mut buff, Action::FinishTargets);
        }
        pay_if_needed(&mut buff);
        settle(&mut buff);
        assert_eq!(buff.counter_count(walker, CounterKind::Loyalty), 4);
        assert_eq!(stats(&buff, bear), if chosen { (4, 4) } else { (2, 2) });
        assert_eq!(
            buff.keywords(bear)
                .contains(Keywords::HASTE.union(Keywords::VIGILANCE)),
            chosen
        );
    }

    act(&mut game, loyalty(walker, 1));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).card, back);
    assert_eq!(game.object_ref(walker), source);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    reject(&mut game, loyalty(walker, 0));
    let wolf = game.controlled_token_ids(player).next().unwrap();
    game.finish_cleanup();
    game.finish_cleanup();
    game.begin_step(Step::Main1);
    game.prepare_triggers();

    let mut team = game.clone();
    act(&mut team, loyalty(walker, 0));
    pay_if_needed(&mut team);
    settle(&mut team);
    team.change_controller(team.object_ref(bear), player);
    let late = put(&mut team, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&team, wolf), (3, 3));
    assert!(team.keywords(wolf).contains(Keywords::TRAMPLE));
    for id in [bear, late] {
        assert_eq!(stats(&team, id), (2, 2));
        assert!(!team.keywords(id).contains(Keywords::TRAMPLE));
    }

    let mut ultimate = game.clone();
    ultimate.add_counter(walker, CounterKind::Loyalty, 3);
    act(&mut ultimate, loyalty(walker, 2));
    pay_if_needed(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(walker).zone, Zone::Graveyard);
    assert!(ultimate.keywords(wolf).contains(Keywords::HASTE));

    act(&mut game, loyalty(walker, 1));
    target(&mut game, Target::Card(bear));
    pay_if_needed(&mut game);
    let mut lost = game.clone();
    lost.move_object(bear, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.object_view(walker).card, back);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(walker).card, front);
    assert_eq!(game.object_ref(walker), source);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    reject(&mut game, loyalty(walker, 0));
}
