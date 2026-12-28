//! Aether Revolt effects that keep exact objects through later decisions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::{temporary_tokens::TokenCleanup, *},
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

const HOPE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Player {
                opponent_only: false,
            },
            predicate: &TargetPredicate::PlayerCombatDamagedBySource,
        })),
        program: &[Instruction::ProhibitNoncreatureCastingUntilNextTurn(
            PlayerSet::Targeted,
        )],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

const ASSEMBLER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 7,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::CreateTargetCopyWithPermanentKeywordsAndCleanup {
                keywords: Keywords::HASTE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 0 },
            },
        ],
        ..ACTIVATION
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..128 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("turn did not reach the requested condition");
}

#[test]
fn sacrificed_source_still_qualifies_the_damaged_player_until_its_controllers_turn() {
    let actor = Player::P0;
    let opponent = actor.other();
    let definition = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &HOPE)]);
    let mut game = scenario(actor);
    let hope = spawn(&mut game, actor, definition, Zone::Battlefield);
    let opt = put(&mut game, opponent, "Opt", Zone::Hand);
    let liberator = put(
        &mut game,
        opponent,
        "Liberator, Urza's Battlethopter",
        Zone::Hand,
    );

    reject(&mut game, activate(hope));
    advance(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: hope });
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, |game| {
        game.state.players[opponent.index()].life == 19
            && game.state.pending == Pending::Priority
            && game.actor() == Some(actor)
    });

    act(&mut game, activate(hope));
    let target = Action::ChooseTarget {
        target: Target::Player(opponent),
    };
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(actor),
        },
    );
    act(&mut game, target);
    pay(&mut game);
    assert_eq!(game.object_view(hope).zone, Zone::Graveyard);
    settle(&mut game);
    act(&mut game, Action::Pass);

    game.state.players[opponent.index()].mana = [0, 3, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: opt });
    let mut allowed = game.clone();
    cast(&mut allowed, liberator, None);
    settle(&mut allowed);
    assert!(allowed.on_battlefield(liberator));

    let old_turn = game.state.turn;
    advance(&mut game, |game| {
        game.state.turn > old_turn && game.state.active == actor
    });
    advance(&mut game, |game| {
        game.state.pending == Pending::Priority && game.actor() == Some(opponent)
    });
    game.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 0];
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: opt })
    );
}

#[test]
fn an_artifact_copy_gets_haste_and_exiles_instead_of_dying_at_the_next_end_step() {
    let actor = Player::P0;
    let definition = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &ASSEMBLER)]);
    let mut game = scenario(actor);
    let assembler = spawn(&mut game, actor, definition, Zone::Battlefield);
    let original = put(&mut game, actor.other(), "Ornithopter", Zone::Battlefield);
    put(
        &mut game,
        actor.other(),
        "Syr Konrad, the Grim",
        Zone::Battlefield,
    );
    let token_id = game.state.objects.len() as CardId;

    act(&mut game, activate(assembler));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(original),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(token_id).card,
        Card::from_name("Ornithopter").unwrap()
    );
    assert_eq!(game.object_view(token_id).controller, actor);
    assert!(
        game.keywords(token_id)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );

    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(!game.on_battlefield(token_id));
    assert!(game.on_battlefield(original));
    assert_eq!(game.state.players[actor.index()].life, 20);
}
