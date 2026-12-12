use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};
const GISA: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeathLinked),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnLinkedCreatureCardsWithKeywords(
            Keywords::DECAYED,
        )],
    }],
    ..CardRules::EMPTY
};
#[test]
fn opposing_deaths_link_tokens_and_animated_lands_but_only_exact_creature_cards_return_under_the_upkeep_controllers_control()
 {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GISA)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let old = g.object_ref(source);
    let a = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.change_object_form(
        g.object_ref(land),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    let token = g.state.objects.len() as CardId;
    g.create_tokens(p.other(), Card::from_catalogue_id(5324), 1, false);
    for id in [a, b, land, token] {
        assert_eq!(g.move_object(id, Zone::Graveyard).destination, Zone::Exile);
    }
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        g.move_object(own, Zone::Graveyard).destination,
        Zone::Graveyard
    );
    g.move_object(b, Zone::Hand);
    g.move_object(b, Zone::Exile);
    g.state.active = p.other();
    g.record_control(old, p.other(), None);
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(source, Zone::Hand);
    settle(&mut g);
    assert_eq!(
        (g.object_view(a).zone, g.object_view(a).controller),
        (Zone::Battlefield, p.other())
    );
    assert!(g.object_view(a).keywords.contains(Keywords::DECAYED));
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    assert_ne!(g.object_view(token).zone, Zone::Battlefield);
    g.move_object(a, Zone::Hand);
    g.move_object(a, Zone::Battlefield);
    assert!(!g.object_view(a).keywords.contains(Keywords::DECAYED));
}
#[test]
fn competing_plain_exile_and_linked_exile_give_distinct_upkeep_results() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GISA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Rest in Peace", Zone::Battlefield);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(bear)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut plain = g.clone();
    act(
        &mut plain,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    let provider = g.object_ref(source);
    act(
        &mut g,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::ExileLinked { source: provider },
        },
    );
    for branch in [&mut g, &mut plain] {
        settle(branch);
        branch.begin_step(Step::Upkeep);
        branch.give_priority();
        branch.prepare_triggers();
        settle(branch);
    }
    assert_eq!(
        (g.object_view(bear).controller, g.object_view(bear).zone),
        (p, Zone::Battlefield)
    );
    assert_eq!(plain.object_view(bear).zone, Zone::Exile);
}
