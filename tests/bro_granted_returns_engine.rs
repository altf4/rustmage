//! Exact self-departure return grants on dying and exiled creatures.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            },
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

fn grant(game: &mut Game, caster: Player, creature: CardId) {
    let spell = spawn(game, caster, Card::LightningBolt, Zone::Hand);
    cast(game, spell, Some(Target::Card(creature)));
    settle(game);
}

#[test]
fn a_granted_return_checks_the_actual_destination_and_exact_new_object() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &GRANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(creature), p)]);
    grant(&mut game, p, creature);
    for zone in [Zone::Exile, Zone::Graveyard] {
        let mut branch = game.clone();
        branch.move_object(creature, zone);
        assert_eq!(branch.state.pending_triggers.len(), 1);
        let trigger = &branch.state.pending_triggers[0];
        assert_eq!(trigger.controller, p);
        let link = trigger.return_link.as_ref().unwrap();
        assert_eq!(link.object, branch.object_ref(creature));
        assert_eq!(link.zone, zone);
        branch.prepare_triggers();
        let mut stale = branch.clone();
        stale.move_object(creature, Zone::Hand);
        stale.move_object(creature, zone);
        settle(&mut stale);
        assert_eq!(stale.object_view(creature).zone, zone);
        settle(&mut branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Hand);
        assert_eq!(branch.object_view(creature).owner, p.other());
    }
    let mut bounced = game.clone();
    bounced.move_object(creature, Zone::Hand);
    assert!(bounced.state.pending_triggers.is_empty());
    game.finish_cleanup();
    game.move_object(creature, Zone::Exile);
    assert!(game.state.pending_triggers.is_empty());
}

#[test]
fn exiled_meld_components_share_one_granted_return_and_each_moves_independently() {
    let removal = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &GRANT), (removal, &EXILE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(
        &mut game,
        p,
        Card::from_catalogue_id(4846),
        Zone::Battlefield,
    );
    let partner = spawn(
        &mut game,
        p,
        Card::from_catalogue_id(1443),
        Zone::Battlefield,
    );
    game.state.step = Step::Draw;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.state.players[p.index()].mana = [8; 6];
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
    let object = game.object_ref(partner);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(source).card, Card::from_catalogue_id(3344));
    grant(&mut game, p, source);
    let exile = spawn(&mut game, p, removal, Zone::Hand);
    cast(&mut game, exile, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose(&mut game, |a| matches!(a, Action::ChooseMeldOrder { .. }));
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(
        trigger
            .return_link
            .as_ref()
            .unwrap()
            .additional_returning
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    let saved = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(partner, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Hand);
    assert_eq!(stale.object_view(partner).zone, Zone::Graveyard);
    stale.restore(&saved).unwrap();
    settle(&mut stale);
    for id in [source, partner] {
        assert_eq!(stale.object_view(id).zone, Zone::Hand);
    }
}
