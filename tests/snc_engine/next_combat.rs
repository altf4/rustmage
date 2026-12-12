use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::RequireTargetsAttackNextControllerCombat],
    ),
    ..CardRules::EMPTY
};

fn resolve_requirement(game: &mut Game, caster: Player, creature: CardId) {
    let spell = put(game, caster, "Opt", Zone::Hand);
    cast(game, spell, Some(Target::Card(creature)));
    settle(game);
}

fn to_attackers(game: &mut Game) {
    while game.state.pending == Pending::Priority {
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
}

#[test]
fn the_requirement_crosses_turns_and_tracks_the_exact_creatures_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SPELL)]);
    for caster in [Player::P0, Player::P1] {
        let owner = caster.other();
        let mut game = scenario(caster);
        let creature = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
        let exact = game.object_ref(creature);
        resolve_requirement(&mut game, caster, creature);
        assert_eq!(game.observe(caster).must_attack_next_combat, [exact]);
        let before_combat = game.snapshot();

        let mut changed_control = game.clone();
        changed_control.record_control(exact, caster, None);
        changed_control.state.objects[creature as usize].summoning_sick = false;
        to_attackers(&mut changed_control);
        reject(&mut changed_control, Action::FinishAttackers);

        let mut blinked = game.clone();
        blinked.move_object(creature, Zone::Exile);
        blinked.move_object(creature, Zone::Battlefield);
        assert!(blinked.observe(owner).must_attack_next_combat.is_empty());

        to_attackers(&mut game);
        act(&mut game, Action::FinishAttackers);
        to_attackers(&mut game);
        assert_eq!(game.state.active, owner);
        assert_eq!(game.observe(owner).must_attack_this_combat, [exact]);
        assert!(game.observe(owner).must_attack_next_combat.is_empty());
        reject(&mut game, Action::FinishAttackers);

        let attack = Action::Attack { card: creature };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == attack)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(owner, game.revision(), index).unwrap();
        act(&mut game, attack);
        assert_eq!(game.snapshot(), indexed.snapshot());
        act(&mut game, Action::FinishAttackers);
        game.restore(&before_combat).unwrap();
        assert_eq!(game.observe(owner).must_attack_next_combat, [exact]);
    }
}

#[test]
fn a_requirement_resolving_after_combat_begins_waits_for_the_extra_combat() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_combats_after_current_main(1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::BeginCombat);
    game.state.players[player.index()].mana = [8; 6];
    resolve_requirement(&mut game, player, creature);

    to_attackers(&mut game);
    act(&mut game, Action::FinishAttackers);
    to_attackers(&mut game);
    assert_eq!(game.state.active, player);
    reject(&mut game, Action::FinishAttackers);

    game.state.objects[creature as usize].tapped = true;
    act(&mut game, Action::FinishAttackers);
    to_attackers(&mut game);
    assert_eq!(game.state.active, player.other());
    assert!(game.observe(player).must_attack_next_combat.is_empty());
    assert!(game.observe(player).must_attack_this_combat.is_empty());
}

#[test]
fn phasing_out_through_the_other_combat_preserves_the_exact_requirement() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let object = game.object_ref(creature);
    resolve_requirement(&mut game, player, creature);
    game.phase_out_batch(&[creature]);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    to_attackers(&mut game);
    assert_eq!(game.observe(player).must_attack_next_combat, [object]);
    act(&mut game, Action::FinishAttackers);
    to_attackers(&mut game);
    assert_eq!(game.state.active, player.other());
    assert_eq!(game.object_ref(creature), object);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    reject(&mut game, Action::FinishAttackers);
}
