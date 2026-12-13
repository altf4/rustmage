//! Resolution-created damage replacements and selections made by Saga chapters.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        source_only: false,
        kinds: 1,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
        keywords: Keywords::NONE,
    },
    amount: 1,
    optional_skip: None,
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            CHOOSE_CREATURE,
            Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const RECEIVER: CardRules = CardRules {
    effect: Effect::Creature(1, 15),
    keywords: Keywords::PREVENT_COMBAT_TO,
    ..CardRules::EMPTY
};
const LEND: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1)),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Opponent,
        }],
    ),
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnGraveyardTargetsWithCreatureTypesAndCounter {
                types: &["Angel", "Warrior"],
                counter: CounterKind::Flying,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const ENTRY_WITNESS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherSubtypeEntersYou("Angel"),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn reach(g: &mut Game, action: &Action) {
    for _ in 0..32 {
        if g.legal_actions().contains(action) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority, "missing {action:?}");
        act(g, Action::Pass);
    }
    panic!("missing {action:?}");
}
fn choose_object(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}
fn install(g: &mut Game, recipient: CardId) -> CardId {
    let controller = g.actor().unwrap();
    let source = put(g, controller, "Divination", Zone::Hand);
    cast(g, source, None);
    let choice = choose_object(g, recipient);
    reach(g, &choice);
    act(g, choice);
    settle(g);
    source
}
fn shock(g: &mut Game, recipient: Target) {
    let actor = g.actor().unwrap();
    let spell = put(g, actor, "Shock", Zone::Hand);
    cast(g, spell, Some(recipient));
    settle(g);
}

#[test]
fn the_fixed_recipient_can_change_control_while_newly_controlled_creatures_receive_protection() {
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &REDIRECT),
        (Card::from_name("Hill Giant").unwrap(), &RECEIVER),
        (Card::from_name("Giant Growth").unwrap(), &LEND),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let receiver = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let former = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, source, None);
    let choose_receiver = choose_object(&g, receiver);
    reach(&mut g, &choose_receiver);
    let ineligible = choose_object(&g, foreign);
    reject(&mut g, ineligible);
    reject(&mut g, Action::FinishEffectChoice);
    let saved = g.snapshot();
    let mut alternate = g.clone();
    let choose_former = choose_object(&alternate, former);
    act(&mut alternate, choose_former);
    settle(&mut alternate);
    assert_eq!(
        alternate.observe(p).creature_damage_redirections[0]
            .recipient
            .card,
        former
    );
    alternate.restore(&saved).unwrap();
    let index = alternate
        .legal_actions()
        .iter()
        .position(|a| a == &choose_receiver)
        .unwrap();
    alternate
        .apply_index(p, alternate.revision(), index)
        .unwrap();
    act(&mut g, choose_receiver);
    assert_eq!(alternate.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    let live = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    for id in [receiver, former] {
        let lend = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, lend, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.object_view(id).controller, p.other());
    }
    shock(&mut g, Target::Card(live));
    assert_eq!(
        (g.object_view(live).damage, g.object_view(receiver).damage),
        (0, 2)
    );
    shock(&mut g, Target::Card(former));
    assert_eq!(g.object_view(former).zone, Zone::Graveyard);
    assert_eq!(g.object_view(receiver).damage, 2);
    shock(&mut g, Target::Player(p));
    assert_eq!(g.state.players[p.index()].life, 18);
    let mut expired = g.clone();
    expired.state.step = Step::End;
    passes(&mut expired);
    assert_eq!(expired.state.active, p.other());
    assert_eq!(expired.observe(p).creature_damage_redirections.len(), 1);
    expired.state.step = Step::End;
    passes(&mut expired);
    assert_eq!(expired.state.active, p);
    assert!(expired.observe(p).creature_damage_redirections.is_empty());
    let prior = g.object_ref(receiver);
    let blink = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, blink, Some(Target::Card(receiver)));
    settle(&mut g);
    assert_ne!(g.object_ref(receiver), prior);
    shock(&mut g, Target::Card(live));
    assert_eq!(
        (g.object_view(live).damage, g.object_view(receiver).damage),
        (2, 0)
    );
}
#[test]
fn replacements_preserve_combat_and_source_and_let_the_affected_controller_order_competing_effects()
{
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &REDIRECT),
        (Card::from_name("Hill Giant").unwrap(), &RECEIVER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let shield = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let extra = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let defender = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    install(&mut g, shield);
    let mut combat = g.clone();
    combat.state.step = Step::End;
    passes(&mut combat);
    for _ in 0..20 {
        if combat
            .legal_actions()
            .contains(&Action::Attack { card: attacker })
        {
            break;
        }
        act(&mut combat, Action::Pass);
    }
    act(&mut combat, Action::Attack { card: attacker });
    act(&mut combat, Action::FinishAttackers);
    passes(&mut combat);
    act(
        &mut combat,
        Action::Block {
            blocker: defender,
            attacker,
        },
    );
    act(&mut combat, Action::FinishBlockers);
    passes(&mut combat);
    assert_eq!(combat.object_view(defender).damage, 0);
    assert_eq!(combat.object_view(shield).damage, 0);
    // That same protection does not prevent damage from the resolution of Shock.
    let mut ordinary = g.clone();
    shock(&mut ordinary, Target::Card(defender));
    assert_eq!(ordinary.object_view(shield).damage, 2);
    install(&mut g, extra);
    let effects = g.observe(p).creature_damage_redirections;
    let card = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, card, Some(Target::Card(defender)));
    passes(&mut g);
    let choices = g.observe(p).replacement_choice.unwrap();
    assert_eq!(choices.creature_damage_redirections, effects);
    assert_eq!(choices.damage.unwrap().source.object, card);
    assert_eq!(g.actor(), Some(p));
    let saved = g.snapshot();
    let mut other = g.clone();
    act(
        &mut g,
        Action::ChooseResolvedDamageReplacement {
            effect: effects[0].id,
        },
    );
    settle(&mut g);
    // Each effect can apply once to the very same damage event, including after redirection.
    assert_eq!(
        (g.object_view(shield).damage, g.object_view(extra).damage),
        (0, 2)
    );
    other.restore(&saved).unwrap();
    act(
        &mut other,
        Action::ChooseResolvedDamageReplacement {
            effect: effects[1].id,
        },
    );
    settle(&mut other);
    assert_eq!(
        (
            other.object_view(shield).damage,
            other.object_view(extra).damage
        ),
        (2, 0)
    );
    assert_eq!(g.object_view(defender).damage, 0);
}
#[test]
fn returned_creature_has_a_removable_flying_counter_and_independent_additional_subtypes_on_its_exact_entry()
 {
    let observer = Card::from_name("Impact Tremors").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &RETURN),
        (observer, &ENTRY_WITNESS),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, observer, Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Exile);
    stale.move_object(bear, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(stale.counter_count(bear, CounterKind::Flying), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::Flying), 1);
    assert_eq!(g.state.players[p.index()].life, 23);
    let view = g.object_view(bear);
    assert!(view.keywords.contains(Keywords::FLYING));
    for subtype in ["Bear", "Angel", "Warrior"] {
        assert!(view.has_subtype(subtype));
    }
    g.pay_counters(bear, &Counters::of(CounterKind::Flying, 1));
    assert!(!g.object_view(bear).keywords.contains(Keywords::FLYING));
    assert!(g.object_view(bear).has_subtype("Angel") && g.object_view(bear).has_subtype("Warrior"));
    let blink = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, blink, Some(Target::Card(bear)));
    settle(&mut g);
    let fresh = g.object_view(bear);
    assert!(
        fresh.has_subtype("Bear") && !fresh.has_subtype("Angel") && !fresh.has_subtype("Warrior")
    );
    assert_eq!(g.state.players[p.index()].life, 23);
}
