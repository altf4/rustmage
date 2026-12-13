use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleControlledSubtypeDamage("Giant");
const BEARER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DEAL: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: one(TargetRule::Any),
    program: &[Instruction::Damage(2)],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    activated: &[DEAL],
    ..CardRules::EMPTY
};

const TORALF: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ExcessDamageToCreatureOrPlaneswalker {
            relation: CastRelation::Opponent,
            noncombat_only: true,
            damage_history: &[],
        },
        targets: one(TargetRule::OtherThanEventObject {
            base: &TargetRule::Any,
            excluded: None,
        }),
        program: &[Instruction::DamageScaled(
            AmountValue::ExcessDamageEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
const AEGAR: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ExcessDamageToCreatureOrPlaneswalker {
            relation: CastRelation::Opponent,
            noncombat_only: false,
            damage_history: &[
                DamageHistorySource::Giant,
                DamageHistorySource::Wizard,
                DamageHistorySource::Spell,
            ],
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const FIVE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(5)]),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_TWO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn target_trigger(g: &mut Game, target: Target) {
    replay(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn priority(g: &mut Game, player: Player) {
    if g.actor() != Some(player) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(player));
}

fn hit(g: &mut Game, controller: Player, name: &str, target: CardId) {
    priority(g, controller);
    let spell = put(g, controller, name, Zone::Hand);
    cast(g, spell, Some(Target::Card(target)));
    pass_pair(g);
}

#[test]
fn toralf_excludes_each_exact_recipient_and_chains_a_new_amount_from_his_own_damage() {
    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &TORALF),
        (named("Bear Cub"), &INDESTRUCTIBLE_TWO),
        (named("Opt"), &FIVE),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let toralf = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
        let second_object = g.object_ref(second);
        // An opponent can cause Toralf's trigger by damaging their own creature.
        hit(&mut g, p.other(), "Opt", first);
        assert_eq!(g.object_view(first).damage, 5);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        let mut departed = g.clone();
        target_trigger(&mut departed, Target::Player(p.other()));
        let packet = departed.state.stack.last().unwrap();
        let receipt = packet.event_object.as_ref().unwrap();
        assert_eq!(receipt.object, departed.object_ref(first));
        assert_eq!(receipt.facts, EventObjectFacts::ExcessDamage { amount: 3 });
        let bounce = put(&mut departed, p, "Unsummon", Zone::Hand);
        priority(&mut departed, p);
        cast(&mut departed, bounce, Some(Target::Card(toralf)));
        settle(&mut departed);
        assert_eq!(departed.object_view(toralf).zone, Zone::Hand);
        assert_eq!(departed.state.players[p.other().index()].life, 17);

        target_trigger(&mut g, Target::Card(second));
        pass_pair(&mut g);
        assert_eq!(g.object_view(second).zone, Zone::Graveyard);
        target_trigger(&mut g, Target::Player(p.other()));
        let receipt = g.state.stack.last().unwrap().event_object.as_ref().unwrap();
        assert_eq!(receipt.object, second_object);
        assert_eq!(receipt.facts, EventObjectFacts::ExcessDamage { amount: 2 });
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 18);
        assert!(
            g.observe(p.other())
                .permanent_damage_history
                .iter()
                .any(|row| row.recipient == second_object
                    && row.source == g.object_ref(toralf)
                    && row.amount == 3)
        );
    }
}

#[test]
fn toralf_checks_final_damage_and_the_planeswalkers_remaining_loyalty() {
    let _rules = fixture_rules::activate(&[(named("Hill Giant"), &TORALF), (named("Opt"), &FIVE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Jace Reawakened", Zone::Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 3));
    let mut prevented = g.clone();
    prevented.add_counter(walker, CounterKind::Shield, 1);
    hit(&mut prevented, p, "Opt", walker);
    assert!(prevented.state.stack.is_empty());
    assert_eq!(prevented.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(prevented.counter_count(walker, CounterKind::Shield), 0);

    let mut lethal = g.clone();
    lethal.add_counter(walker, CounterKind::Loyalty, 2);
    hit(&mut lethal, p, "Opt", walker);
    assert_eq!(lethal.object_view(walker).zone, Zone::Graveyard);
    assert!(lethal.state.stack.is_empty());
    hit(&mut g, p, "Opt", walker);
    target_trigger(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

fn ability_hit(g: &mut Game, player: Player, source: CardId, target: CardId) {
    priority(g, player);
    choose(
        g,
        |action| matches!(action, Action::Activate {card, ability: 0, target: Some(Target::Card(id)), ..} if *card == source && *id == target),
    );
    settle(g);
}

#[test]
fn aegar_can_enter_after_a_qualifying_hit_and_checks_its_controller_and_recipient_at_that_time() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &AEGAR),
        (named("Hill Giant"), &DEALER),
        (named("Ghitu Lavarunner"), &DEALER),
        (named("Bear Cub"), &DEALER),
        (named("Opt"), &FIVE),
    ]);
    let p = Player::P1;
    for (name, own, qualifies) in [
        ("Hill Giant", true, true),
        ("Ghitu Lavarunner", true, true),
        ("Shock", true, true),
        ("Bear Cub", true, false),
        ("Ghitu Lavarunner", false, false),
        ("Shock", false, false),
    ] {
        let mut g = scenario(p);
        let target = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        let controller = if own { p } else { p.other() };
        if name == "Shock" {
            hit(&mut g, controller, name, target);
        } else {
            let source = put(&mut g, controller, name, Zone::Battlefield);
            ability_hit(&mut g, controller, source, target);
            g.change_controller(g.object_ref(source), controller.other());
            g.move_object(source, Zone::Hand);
        }
        assert_eq!(g.object_view(target).damage, 2);
        let old_object = g.object_ref(target);
        let view = g.observe(p.other());
        let row = view
            .permanent_damage_history
            .iter()
            .find(|row| row.recipient == old_object)
            .unwrap();
        assert_eq!(row.spell_controllers != 0, name == "Shock");
        assert_eq!(row.giant_controllers != 0, name == "Hill Giant");
        assert_eq!(row.wizard_controllers != 0, name == "Ghitu Lavarunner");
        put(&mut g, p, "Short Bow", Zone::Battlefield);
        let mut blink = g.clone();
        blink.move_object(target, Zone::Hand);
        blink.move_object(target, Zone::Battlefield);
        assert_ne!(blink.object_ref(target), old_object);
        hit(&mut blink, p.other(), "Opt", target);
        settle(&mut blink);
        assert_eq!(blink.state.players[p.index()].cards_drawn_this_turn, 0);
        hit(&mut g, p.other(), "Opt", target);
        assert_eq!(g.state.stack.len(), usize::from(qualifies));
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(qualifies)
        );
    }
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn replay(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut branch = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}

#[test]
fn giant_trample_assigns_lethal_before_the_two_recipients_double_independently() {
    let _rules = fixture_rules::activate(&[
        (named("Grizzly Bears"), &BEARER),
        (named("Hill Giant"), &DEALER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let blocking = g.object_ref(blocker);
        pass_pair(&mut g);
        pass_pair(&mut g);
        act(&mut g, Action::Attack { card: giant });
        act(&mut g, Action::FinishAttackers);
        pass_pair(&mut g);
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: giant,
            },
        );
        act(&mut g, Action::FinishBlockers);
        pass_pair(&mut g);
        let range = g.damage_assignment_range().unwrap();
        assert_eq!(
            (range.target, range.minimum, range.maximum),
            (Target::Card(blocker), 2, 5)
        );
        reject(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: 1,
            },
        );
        replay(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount: 2,
            },
        );
        assert_eq!(g.state.players[p.other().index()].life, 14);
        assert_eq!(g.object_view(giant).damage, 2);
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        assert!(
            g.observe(p)
                .permanent_damage_history
                .iter()
                .any(|row| row.recipient == blocking
                    && row.source == g.object_ref(giant)
                    && row.amount == 4)
        );
    }
}

#[test]
fn a_departed_giant_uses_its_last_controller_while_ordinary_spells_and_other_giants_keep_their_damage()
 {
    let _rules = fixture_rules::activate(&[
        (named("Grizzly Bears"), &BEARER),
        (named("Hill Giant"), &DEALER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let target = Target::Player(p.other());
        g.change_controller(g.object_ref(giant), p);
        choose(
            &mut g,
            |a| matches!(a, Action::Activate { card, ability: 0, target: Some(t), .. } if *card == giant && *t == target),
        );
        act(&mut g, Action::Pass);
        let bounce = put(&mut g, p.other(), "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(giant)));
        settle(&mut g);
        assert_eq!(g.object_view(giant).zone, Zone::Hand);
        assert_eq!(g.state.players[p.other().index()].life, 16);
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(target));
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 14);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        act(&mut g, Action::Pass);
        choose(
            &mut g,
            |a| matches!(a, Action::Activate { card, ability: 0, target: Some(Target::Player(v)), .. } if *card == enemy && *v == p),
        );
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 18);
    }
}
