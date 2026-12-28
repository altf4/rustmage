//! Noncopyable activations on exact recipients with source-dependent duration.
use crate::support::*;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const QUICKSMITH: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::GrantTargetActivationWhileSourceControlled(0)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage(2)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn main_grant(game: &mut Game, donor: CardId, recipient: CardId) {
    cast(game, donor, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    pass_pair(game);
}

fn grant_action(game: &Game, recipient: CardId) -> Action {
    let source = game.object_ref(recipient);
    game.legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::AnnounceSelfGrantedAbility { source: recipient, .. } if *recipient == source))
        .expect("granted artifact activation")
}

fn give_priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}

#[test]
fn quicksmith_grant_expires_on_donor_control_loss_but_survives_recipient_control_loss() {
    let provider = Card::from_name("Elvish Visionary").unwrap();
    let redirect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &QUICKSMITH), (redirect, &STEAL)]);
    let mut game = scenario(P);
    let donor = spawn(&mut game, P, provider, Zone::Hand);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let steal = spawn(&mut game, Q, redirect, Zone::Hand);
    let reclaim = spawn(&mut game, P, redirect, Zone::Hand);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    main_grant(&mut game, donor, artifact);
    let action = grant_action(&game, artifact);

    let mut donor_loss = game.clone();
    give_priority(&mut donor_loss, Q);
    cast(&mut donor_loss, steal, Some(Target::Card(donor)));
    pass_pair(&mut donor_loss);
    assert_eq!(donor_loss.object_view(donor).controller, Q);
    give_priority(&mut donor_loss, P);
    reject(&mut donor_loss, action.clone());
    cast(&mut donor_loss, reclaim, Some(Target::Card(donor)));
    pass_pair(&mut donor_loss);
    assert_eq!(donor_loss.object_view(donor).controller, P);
    reject(&mut donor_loss, action);

    give_priority(&mut game, Q);
    cast(&mut game, steal, Some(Target::Card(artifact)));
    pass_pair(&mut game);
    give_priority(&mut game, Q);
    let action = grant_action(&game, artifact);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, action);
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(artifact).tapped);
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.source.unwrap().object, game.object_ref(artifact));
    assert_eq!(item.controller, Q);

    give_priority(&mut game, P);
    cast(&mut game, bounce, Some(Target::Card(donor)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Hand);
    assert!(game.observe(Q).self_granted_abilities.is_none());
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn quicksmith_grant_is_never_installed_if_the_exact_donor_already_left() {
    let provider = Card::from_name("Elvish Visionary").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &QUICKSMITH)]);
    let mut game = scenario(P);
    let donor = spawn(&mut game, P, provider, Zone::Hand);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    cast(&mut game, donor, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    cast(&mut game, bounce, Some(Target::Card(donor)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Hand);
    pass_pair(&mut game);
    assert!(game.observe(P).self_granted_abilities.is_none());
}

#[test]
fn phasing_the_donor_out_ends_the_grant_through_phasing_back_in() {
    let provider = Card::from_name("Elvish Visionary").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &QUICKSMITH)]);
    let mut game = scenario(P);
    let donor = spawn(&mut game, P, provider, Zone::Hand);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let phase = put(&mut game, P, "Slip Out the Back", Zone::Hand);
    main_grant(&mut game, donor, artifact);
    let action = grant_action(&game, artifact);
    cast(&mut game, phase, Some(Target::Card(donor)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::PhasedOut);
    reject(&mut game, action.clone());
    game.phase_in_for_untap(P);
    assert!(game.on_battlefield(donor));
    reject(&mut game, action);
}
