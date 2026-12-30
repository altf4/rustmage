use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn observer(abilities: &'static [TriggeredAbility]) -> CardRules {
    CardRules {
        effect: Effect::Creature(2, 2),
        triggers: abilities,
        ..CardRules::EMPTY
    }
}
const fn drain(condition: TriggerCondition) -> TriggeredAbility {
    TriggeredAbility {
        condition,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }
}
const BOTH: CardRules = observer(&[drain(
    TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary,
)]);
const HUMAN: CardRules = observer(&[drain(
    TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies("Human"),
)]);

fn resolve_events(g: &mut Game) {
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(g);
}

#[test]
fn library_arrivals_and_creature_deaths_see_both_players_through_the_correct_event_worlds() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BOTH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let a = put(&mut g, p, "Bear Cub", Zone::Library);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Library);
    let spell = put(&mut g, p.other(), "Shock", Zone::Library);
    let discarded = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let batch = g.move_objects_raw(&[a, b, spell], Zone::Graveyard);
    g.finish_zone_events(&batch, &[]);
    g.move_object(discarded, Zone::Graveyard);
    resolve_events(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    resolve_events(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 16);
}

#[test]
fn own_entry_or_other_nontoken_subtype_death_is_one_ability_and_includes_kindred() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.move_object(source, Zone::Battlefield);
    resolve_events(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    let own = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    g.move_object(foreign, Zone::Graveyard);
    g.move_object(own, Zone::Graveyard);
    resolve_events(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    g.move_object(source, Zone::Graveyard);
    resolve_events(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}
