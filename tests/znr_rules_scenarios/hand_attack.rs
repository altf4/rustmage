//! Hand abilities that return an unblocked attacker and choose a new defender on entry.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PRICE: ManaCost = ManaCost {
    generic: 2,
    colored: [0, 1, 1, 0, 0, 0],
};
const HAND_ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Hand,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: PRICE.generic,
        colored: PRICE.colored,
        mana_component: true,
        additional: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnUnblockedAttacker,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: Some("Rogue"),
            },
        }),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::PutHandSourceAttackingChosenDefender],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
    cycling: false,
};
const HAND_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[HAND_ABILITY, ActivatedAbility::ninjutsu(PRICE)],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 8)],
    }],
    ..CardRules::EMPTY
};
const DISCOUNT_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::NinjutsuActivationReduction(1)],
}];
const NINJUTSU_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: DISCOUNT_GROUP,
    extras: &CardExtras {
        static_ability_groups: DISCOUNT_GROUP,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NinjutsuActivated,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn declare_attackers(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    pair(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}
fn unblocked(game: &mut Game, card: CardId) {
    declare_attackers(game, &[card]);
    pair(game);
    act(game, Action::FinishBlockers);
}
fn choose_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    replay(game, Action::ChooseAdditionalCost { object });
    pay(game);
}
fn replay(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let player = game.actor().unwrap();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap_or_else(|| panic!("missing {action:?} in {:?}", indexed.state.pending));
    assert_eq!(
        indexed.apply_index(player.other(), indexed.revision(), index),
        Err(Error::WrongActor)
    );
    assert_eq!(indexed.snapshot(), before);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}
fn publicly_known(game: &Game, viewer: Player, source: ObjectRef) -> bool {
    let view = game.observe(viewer);
    let known = view.known_hand.contains(&source);
    assert_eq!(
        known,
        view.objects
            .iter()
            .any(|object| object.reference == source && object.zone == Zone::Hand)
    );
    known
}

#[test]
fn only_the_exact_unblocked_rogue_pays_and_ninjutsu_reductions_and_events_remain_distinct() {
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &HAND_CREATURE),
        (Card::HillGiant, &NINJUTSU_OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
        let twin = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
        let hand = game.object_ref(source);
        let hidden_twin = game.object_ref(twin);
        spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let stolen = put(&mut game, other, "Brinebarrow Intruder", Zone::Battlefield);
        game.state.objects[stolen as usize].controller = player;
        let blocked = put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
        let other_type = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let idle = put(&mut game, player, "Mistwalker", Zone::Battlefield);
        let blocker = put(&mut game, other, "Mistwalker", Zone::Battlefield);
        reject(&mut game, activate(source, 0));
        declare_attackers(&mut game, &[stolen, blocked, other_type]);
        game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 2];
        reject(&mut game, activate(source, 0));
        pair(&mut game);
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: blocked,
            },
        );
        act(&mut game, Action::FinishBlockers);
        game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 1];
        reject(&mut game, activate(source, 0));
        assert!(!publicly_known(&game, other, hand));
        let mut keyword = game.clone();
        replay(&mut keyword, activate(source, 1));
        choose_cost(&mut keyword, other_type);
        assert_eq!(keyword.state.stack.len(), 2);
        settle(&mut keyword);
        assert_eq!(keyword.state.players[player.index()].life, 23);
        assert!(
            keyword
                .state
                .attackers
                .iter()
                .any(|a| a.card == source && a.defender == Some(CombatDefender::Player(other)))
        );

        game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 2];
        let hidden = game.snapshot();
        replay(&mut game, activate(source, 0));
        assert!(publicly_known(&game, other, hand));
        assert!(!publicly_known(&game, other, hidden_twin));
        let offered: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ChooseAdditionalCost { object } => Some(object),
                _ => None,
            })
            .collect();
        assert_eq!(offered, vec![game.object_ref(stolen)]);
        for illegal in [blocked, other_type, idle, blocker] {
            let object = game.object_ref(illegal);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let stale = ObjectRef {
            generation: game.object_ref(stolen).generation + 1,
            ..game.object_ref(stolen)
        };
        reject(&mut game, Action::ChooseAdditionalCost { object: stale });
        choose_cost(&mut game, stolen);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].ninjutsu_defender, None);
        assert_eq!(game.state.stack[0].source.unwrap().object, hand);
        assert_eq!(
            (
                game.object_view(stolen).zone,
                game.object_view(stolen).owner
            ),
            (Zone::Hand, other)
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        assert!(game.object_view(source).tapped);
        assert!(!game.object_view(source).entered_from_cast_spell);
        assert_eq!(
            game.observe(other).players[player.index()].spells_cast_this_turn,
            0
        );
        assert!(
            !game
                .state
                .attacked_this_turn
                .contains(&game.object_ref(source))
        );
        assert_eq!(game.object_view(twin).zone, Zone::Hand);
        game.restore(&hidden).unwrap();
        assert!(!publicly_known(&game, other, hand));
        assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
        assert_eq!(game.state.players[player.index()].mana, [0, 1, 1, 0, 0, 2]);
    }
}

#[test]
fn a_changeling_can_pay_at_end_of_combat_and_the_entrant_chooses_a_current_defender() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &HAND_CREATURE)]);
    let player = Player::P1;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let rogue = put(&mut game, player, "Mistwalker", Zone::Battlefield);
    unblocked(&mut game, rogue);
    for _ in 0..6 {
        if game.state.step == Step::EndCombat {
            break;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::EndCombat);
    assert!(game.state.players[other.index()].life < 20);
    game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 2];
    let original = game
        .state
        .attackers
        .iter()
        .find(|a| a.card == rogue)
        .unwrap()
        .defender;
    assert_eq!(original, Some(CombatDefender::Player(other)));
    replay(&mut game, activate(source, 0));
    choose_cost(&mut game, rogue);
    let walker = put(
        &mut game,
        other,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let siege = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let battle = game.object_ref(siege);
    game.set_battle_protector(battle, other);
    game.add_counter(siege, CounterKind::Defense, 6);
    pair(&mut game);
    let choice = game.snapshot();
    let defenders = [
        CombatDefender::Planeswalker(game.object_ref(walker)),
        CombatDefender::Battle(battle),
        CombatDefender::Player(other),
    ];
    for defender in defenders {
        game.restore(&choice).unwrap();
        let source_hidden = game.object_ref(source);
        assert!(publicly_known(&game, other, source_hidden));
        reject(
            &mut game,
            Action::ChooseEntryAttackingDefender {
                defender: CombatDefender::Player(player),
            },
        );
        replay(&mut game, Action::ChooseEntryAttackingDefender { defender });
        settle(&mut game);
        assert!(
            game.state
                .attackers
                .iter()
                .any(|a| a.card == source && a.defender == Some(defender))
        );
        assert!(game.object_view(source).tapped);
        assert!(
            !game
                .state
                .attacked_this_turn
                .contains(&game.object_ref(source))
        );
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn a_stale_hand_incarnation_cannot_enter_even_after_a_second_activation_or_a_return_to_hand() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &HAND_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let original = game.object_ref(source);
    let one = put(&mut game, player, "Mistwalker", Zone::Battlefield);
    let two = put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    declare_attackers(&mut game, &[one, two]);
    pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    game.state.players[player.index()].mana = [0, 2, 2, 0, 0, 4];
    for rogue in [one, two] {
        act(&mut game, activate(source, 0));
        choose_cost(&mut game, rogue);
    }
    assert_eq!(game.state.stack.len(), 2);
    let paid = game.snapshot();
    pair(&mut game);
    let entered = game.object_ref(source);
    assert_ne!(entered, original);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut game, bounce, Some(Target::Card(source)));
    settle(&mut game);
    assert_ne!(game.object_ref(source), entered);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert!(game.state.attackers.iter().all(|a| a.card != source));
    game.restore(&paid).unwrap();
    settle(&mut game);
    assert_eq!(game.object_ref(source), entered);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(
        game.state
            .attackers
            .iter()
            .filter(|a| a.card == source)
            .count(),
        1
    );
}

#[test]
fn a_private_hand_choice_preserves_the_exact_reveal_only_while_the_activation_is_live() {
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &HAND_CREATURE),
        (Card::Shock, &COUNTER_ABILITY),
    ]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let twin = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let original = game.object_ref(source);
    let hidden_twin = game.object_ref(twin);
    let rogue = put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    let target = spawn(&mut game, other, Card::HillGiant, Zone::Battlefield);
    let more = put(&mut game, player, "Bear Cub", Zone::Hand);
    let spites = [0; 2].map(|_| put(&mut game, player, "Volcanic Spite", Zone::Hand));
    let counter = spawn(&mut game, player, Card::Shock, Zone::Hand);
    unblocked(&mut game, rogue);
    game.state.players[player.index()].mana = [8; 6];
    act(&mut game, activate(source, 0));
    choose_cost(&mut game, rogue);
    let ability = game.state.stack.last().unwrap().id;
    for (i, (spite, bottom)) in spites.into_iter().zip([rogue, more]).enumerate() {
        if i == 1 {
            cast(&mut game, counter, Some(Target::Stack(ability)));
            pair(&mut game);
            assert!(game.state.stack.is_empty());
        }
        let victim = if i == 0 {
            target
        } else {
            spawn(&mut game, other, Card::HillGiant, Zone::Battlefield)
        };
        cast(&mut game, spite, Some(Target::Card(victim)));
        pair(&mut game);
        let object = game.object_ref(bottom);
        replay(&mut game, Action::BottomHandCard { object });
        assert_eq!(publicly_known(&game, other, original), i == 0);
        assert!(!publicly_known(&game, other, hidden_twin));
    }
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(game.object_view(rogue).zone, Zone::Library);
}

#[test]
fn an_opponents_copy_cannot_take_the_revealed_creature_from_its_owners_hand() {
    let copy = Card::from_name("Opt").unwrap();
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Ability),
            &[Instruction::CopyTargetAbility { group: 0 }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &HAND_CREATURE), (copy, &COPY)]);
    let player = Player::P1;
    let other = player.other();
    for ability in [0, 1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
        let hand = game.object_ref(source);
        let rogue = put(&mut game, player, "Mistwalker", Zone::Battlefield);
        let response = spawn(&mut game, other, copy, Zone::Hand);
        unblocked(&mut game, rogue);
        game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 2];
        game.state.players[other.index()].mana = [0, 1, 0, 0, 0, 0];
        act(&mut game, activate(source, ability));
        choose_cost(&mut game, rogue);
        let original = game.state.stack.last().unwrap().id;
        act(&mut game, Action::Pass);
        cast(&mut game, response, Some(Target::Stack(original)));
        pair(&mut game);
        let copied = game.state.stack.last().unwrap();
        assert!(copied.is_copy);
        assert_eq!(copied.controller, other);
        pair(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.object_view(source).zone, Zone::Hand);
        assert!(publicly_known(&game, other, hand));
        settle(&mut game);
        assert_eq!(game.object_view(source).controller, player);
        assert!(
            game.state
                .attackers
                .iter()
                .any(|attack| attack.card == source)
        );
    }
}

#[test]
fn the_revealed_hand_source_remains_public_during_a_nested_treasure_payment() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &HAND_CREATURE)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let twin = spawn(&mut game, player, Card::GoblinPiker, Zone::Hand);
    let hand = game.object_ref(source);
    let concealed = game.object_ref(twin);
    let rogue = put(&mut game, player, "Mistwalker", Zone::Battlefield);
    let factory = Card::from_name("@token/b60f6cd3b44b22bd289fe4e2").unwrap();
    game.create_tokens(player, factory, 1, false);
    let treasure = game.controlled_token_ids(player).next().unwrap();
    unblocked(&mut game, rogue);
    game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 1];
    let hidden = game.snapshot();
    replay(&mut game, activate(source, 0));
    let object = game.object_ref(rogue);
    act(&mut game, Action::ChooseAdditionalCost { object });
    let mana = Action::ActivateMana {
        card: treasure,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0; 6],
    };
    replay(&mut game, mana);
    assert!(publicly_known(&game, other, hand));
    assert!(!publicly_known(&game, other, concealed));
    assert_eq!(
        game.observe(other).suspended_mana_announcements[0]
            .item
            .source
            .unwrap()
            .object,
        hand
    );
    choose(&mut game, |action| {
        matches!(action, Action::ChooseMana { .. })
    });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    game.restore(&hidden).unwrap();
    assert!(!publicly_known(&game, other, hand));
    assert_eq!(game.object_view(rogue).zone, Zone::Battlefield);
    assert_eq!(game.object_view(treasure).zone, Zone::Battlefield);
}
