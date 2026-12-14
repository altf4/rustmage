//! A resolution-owned assignment ability on the exact creature cohort.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(
                SelfGrantedAbilityKind::CombatDamageAsUnblocked,
            ),
        ],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn declare_block(game: &mut Game, attacker: CardId, blocker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::Block { blocker, attacker });
    act(game, Action::FinishBlockers);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn cohort_grant_survives_source_departure_and_allows_each_assignment_route() {
    let definition = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GRANT)]);
    let player = Player::P0;
    let defender = player.other();
    let mut root = scenario(player);
    let source = spawn(&mut root, player, definition, Zone::Battlefield);
    let attacker = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut root, defender, "Hill Giant", Zone::Battlefield);
    choose(&mut root, |action| {
        matches!(
            action,
            Action::Activate { card, ability: 0, .. } | Action::AnnounceActivate { card, ability: 0, .. }
                if *card == source
        )
    });
    if matches!(root.state.pending, Pending::PayCosts { .. }) {
        pay(&mut root);
    }
    root.move_object(source, Zone::Graveyard);
    settle(&mut root);
    let late_creature = put(&mut root, player, "Bear Cub", Zone::Battlefield);

    let exact_attacker = root.object_ref(attacker);
    let grants = root.observe(player).self_granted_abilities.unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].recipient, exact_attacker);
    assert_eq!(grants[0].expires_turn, Some(root.state.turn));
    assert!(grants[0].available);

    let mut late = root.clone();
    declare_block(&mut late, late_creature, blocker);
    assert_eq!(late.state.players[defender.index()].life, 20);
    assert_eq!(late.object_view(blocker).damage, 2);

    let mut blanked = root.clone();
    blanked.remove_abilities_exact(
        &[exact_attacker],
        root.object_ref(source),
        defender,
        AnimationDuration::EndOfTurn,
    );
    declare_block(&mut blanked, attacker, blocker);
    assert_eq!(blanked.state.players[defender.index()].life, 20);
    assert_eq!(blanked.object_view(blocker).damage, 2);

    declare_block(&mut root, attacker, blocker);
    assert!(root.state.attackers[0].blocked);
    let damage_choice = |accept| Action::ChooseDamageAsUnblocked {
        source: exact_attacker,
        accept,
    };
    let snapshot = root.snapshot();
    let revision = root.revision();
    let index = root
        .legal_actions()
        .iter()
        .position(|action| *action == damage_choice(true))
        .unwrap();
    let mut indexed = root.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut root, damage_choice(true));
    assert_eq!(root.snapshot(), indexed.snapshot());
    assert_eq!(root.state.players[defender.index()].life, 18);
    assert_eq!(root.object_view(blocker).damage, 0);
    assert_eq!(root.object_view(attacker).zone, Zone::Graveyard);

    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, damage_choice(false));
    assert_eq!(indexed.state.players[defender.index()].life, 20);
    assert_eq!(indexed.object_view(blocker).damage, 2);
    assert_eq!(indexed.object_view(attacker).zone, Zone::Graveyard);
}
