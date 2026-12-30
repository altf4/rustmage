//! Resolution snapshots for team-wide modifiers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const SHARE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        &[Instruction::ShareControlledCreatureKeywords(
            Keywords::FLYING
                .union(Keywords::HEXPROOF_ABILITIES)
                .union(Keywords::VIGILANCE)
                .union(Keywords::SKULK),
        )],
    )],
    ..CardRules::EMPTY
};

#[test]
fn team_keyword_union_survives_source_departure_and_uses_live_donors_only() {
    let body = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(body, &SHARE)]);
    let p = Player::P1;
    let mut g = scenario(p.other());
    let source = spawn(&mut g, p, body, Zone::Battlefield);
    let member = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut g, p, "Warden of Evos Isle", Zone::Battlefield);
    let knight = put(&mut g, p, "Knight of Grace", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let bounce = put(&mut g, p.other(), "Unsummon", Zone::Hand);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    g.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 0];
    let mut absent = g.clone();
    cast(&mut absent, bounce, Some(Target::Card(flyer)));
    settle(&mut absent);
    assert!(!absent.keywords(member).contains(Keywords::FLYING));
    let black = Keywords::hexproof_from_color(ChoiceColor::Black);
    assert!(absent.keywords(member).contains(black));
    cast(&mut g, bounce, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    for id in [member, knight, flyer] {
        let abilities = g.keywords(id);
        assert!(abilities.contains(black.union(Keywords::FLYING)));
        assert!(!abilities.intersects(Keywords::HEXPROOF.union(Keywords::VIGILANCE)));
    }
    assert!(!g.keywords(enemy).contains(black));
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(!g.keywords(late).intersects(black.union(Keywords::FLYING)));
    g.move_object(flyer, Zone::Graveyard);
    assert!(g.keywords(member).contains(Keywords::FLYING));
    g.move_object(member, Zone::Exile);
    g.move_object(member, Zone::Battlefield);
    assert!(!g.keywords(member).intersects(black.union(Keywords::FLYING)));
}

#[test]
fn untap_observer_sees_the_modifier_and_stun_does_not_undo_it() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesUntapped,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    const BOOST: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ModifyThenUntap {
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                    keywords: Keywords::LIFELINK,
                },
            )],
        ),
        ..CardRules::EMPTY
    };
    let body = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(body, &WATCHER), (Card::Shock, &BOOST)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let untaps = spawn(&mut g, p, body, Zone::Battlefield);
    let stunned = spawn(&mut g, p, body, Zone::Battlefield);
    let enemy = spawn(&mut g, p.other(), body, Zone::Battlefield);
    let ready = spawn(&mut g, p, body, Zone::Battlefield);
    for id in [untaps, stunned, enemy] {
        g.state.objects[id as usize].tapped = true;
    }
    g.add_counter(stunned, CounterKind::Stun, 1);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    let trigger = g.state.stack.last().unwrap().source.unwrap();
    assert_eq!(trigger.id, untaps);
    assert_eq!(trigger.facts.power, 3);
    assert!(!g.object_view(untaps).tapped);
    assert!(g.object_view(stunned).tapped);
    assert_eq!(g.counter_count(stunned, CounterKind::Stun), 0);
    for id in [untaps, ready, stunned] {
        assert_eq!(g.stats(id).power, 3);
        assert!(g.keywords(id).contains(Keywords::LIFELINK));
    }
    assert!(g.object_view(enemy).tapped);
    assert_eq!(g.stats(enemy).power, 2);
    assert!(!g.keywords(enemy).contains(Keywords::LIFELINK));
}
