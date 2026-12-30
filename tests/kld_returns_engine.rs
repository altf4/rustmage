//! Exact simultaneous hand returns and physical-cards arrival receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ANCIENT: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 8,
                }),
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::OTHER_CREATURES,
                    predicates: &[],
                    effect: BattlefieldGroupEffect::ReturnToHand,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NoncreaturePermanentsReturnedToHand,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

const OUTCOME: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(
            0,
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Nontoken,
            },
        ),
        &[
            Instruction::all_targets(TargetMove::HandCountedForController),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn branch(game: &mut Game, action: Action) {
    let original = game.snapshot();
    let mut indexed = game.clone();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&original).unwrap();
    assert_eq!(indexed.snapshot(), original);
}

#[test]
fn group_return_excludes_the_exact_creature_source_and_includes_its_blinked_successor() {
    let proxy = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &ANCIENT)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, proxy, Zone::Battlefield);
    let original = game.object_ref(source);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let blink = put(&mut game, P, "Cloudshift", Zone::Hand);

    game.state.players[P.index()].add_player_counter(PlayerCounterKind::Energy, 8);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(
        game.state.players[P.index()].player_counter(PlayerCounterKind::Energy),
        0
    );

    let mut retained = game.clone();
    settle(&mut retained);
    assert_eq!(retained.object_view(source).zone, Zone::Battlefield);
    assert_eq!(retained.object_view(other).zone, Zone::Hand);
    assert_eq!(retained.object_view(enemy).zone, Zone::Hand);
    assert_eq!(retained.object_view(land).zone, Zone::Battlefield);

    cast(&mut game, blink, Some(Target::Card(source)));
    passes(&mut game);
    assert_ne!(game.object_ref(source), original);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn aether_tradewinds_is_one_departure_and_returns_the_surviving_group() {
    let observer = Card::from_name("Llanowar Elves").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let mut game = scenario(P);
    let observer = spawn(&mut game, P, observer, Zone::Battlefield);
    let own = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let other = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let counter = put(&mut game, Q, "Naturalize", Zone::Hand);
    let cast_id = put(&mut game, P, "Aether Tradewinds", Zone::Hand);
    announce(
        &mut game,
        cast_id,
        &[Target::Card(own), Target::Card(other)],
    );

    let mut single = game.clone();
    act(&mut single, Action::Pass);
    cast(&mut single, counter, Some(Target::Card(own)));
    settle(&mut single);
    assert_eq!(single.object_view(own).zone, Zone::Graveyard);
    assert_eq!(single.object_view(other).zone, Zone::Hand);
    assert_eq!(single.state.players[P.index()].life, 21);

    act(&mut game, Action::Pass);
    branch(&mut game, Action::Pass);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.object_view(other).controller, Q);
    let pending = game
        .state
        .pending_triggers
        .iter()
        .chain(&game.state.ordering_triggers);
    let triggers = game
        .state
        .stack
        .iter()
        .chain(pending)
        .filter(|item| item.source.is_some_and(|source| source.id == observer))
        .count();
    assert_eq!(triggers, 1, "one noncreature hand-return event");
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
}

struct ResetPrevention;
impl Drop for ResetPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
    }
}

#[test]
fn outcome_draws_only_for_cards_that_actually_reach_its_controllers_hand() {
    let proxy = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &OUTCOME)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, proxy, Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[foreign as usize].controller = P;
    let blinked = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let prevented = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blink = put(&mut game, P, "Cloudshift", Zone::Hand);
    let land = put(&mut game, P, "Island", Zone::Battlefield);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(P, Card::DrakeToken, 1, false);
    let draw = put(&mut game, P, "Lightning Bolt", Zone::Library);

    let mut zero = game.clone();
    cast(&mut zero, spell, None);
    settle(&mut zero);
    assert_eq!(zero.state.players[P.index()].cards_drawn_this_turn, 0);

    act(&mut game, Action::AnnounceCast { card: spell });
    for id in [land, token] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [own, foreign, blinked, prevented] {
        branch(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    cast(&mut game, blink, Some(Target::Card(blinked)));
    passes(&mut game);
    act(&mut game, Action::Pass);
    {
        let _reset = ResetPrevention;
        zone_replacements::TEST_PREVENT_ZONE_MOVE
            .with(|slot| slot.set(Some(game.object_ref(prevented))));
        branch(&mut game, Action::Pass);
    }
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).controller, Q);
    assert_eq!(game.object_view(blinked).zone, Zone::Battlefield);
    assert_eq!(game.object_view(prevented).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert!(!game.observe(Q).known_hand.contains(&game.object_ref(draw)));
}
