//! Costs per opposing spell or ability use one aggregate mana window.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DENIAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CounterOpponentsUnlessPayEach(4)],
    ),
    ..CardRules::EMPTY
};
const EMPTY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn select(id: u64) -> Action {
    Action::SelectStackPayment { id }
}

#[test]
fn one_aggregate_payment_saves_a_spell_and_an_ability_but_skips_restricted_mana() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &DENIAL),
        (Card::LightningBolt, &EMPTY),
        (Card::HillGiant, &WATCH),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, source, None);
    pair(&mut g);
    let trigger = g.state.stack.last().unwrap().id;
    let mut spells = Vec::new();
    for player in [p, p, p.other(), p] {
        g.state.priority = player;
        let card = put(&mut g, player, "Lightning Bolt", Zone::Hand);
        cast(&mut g, card, None);
        spells.push(g.state.stack.last().unwrap().id);
    }
    g.state
        .uncounterable_spell_ids
        .get_or_insert_with(Default::default)
        .push(spells[3]);
    act(&mut g, Action::Pass);
    let denial = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, denial, None);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 7, 0];
    g.add_quality_mana(
        p,
        [0, 0, 0, 0, 0, 8],
        Some(mana_lots::Quality {
            restriction: mana_lots::ManaRestrictionView::ArtifactSpell,
            ..mana_lots::Quality::ORDINARY
        }),
    );
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    pair(&mut g);
    assert_eq!(g.actor(), Some(p));
    let mut none = g.clone();
    branch(&mut none, Action::DeclineResolutionMana);
    let remaining = |g: &Game| g.state.stack.iter().map(|s| s.id).collect::<Vec<_>>();
    assert_eq!(remaining(&none), [spells[2], spells[3]]);
    reject(&mut g, Action::ConfirmStackPayments);
    reject(&mut g, select(spells[2]));
    reject(&mut g, select(u64::MAX));
    let action = select(spells[1]);
    assert_eq!(
        serde_json::from_str::<Action>(&serde_json::to_string(&action).unwrap()).unwrap(),
        action
    );
    branch(&mut g, action);
    reject(&mut g, select(spells[1]));
    branch(&mut g, select(trigger));
    reject(&mut g, select(spells[0]));
    reject(&mut g, Action::DeclineResolutionMana);
    for player in [p, p.other()] {
        let request = g.observe(player).resolution_payment.unwrap();
        assert_eq!(request.cost.generic, 8);
        let selected: rustmage::StackPaymentView = request.stack_payment.unwrap();
        assert!(!selected.confirmed);
        assert_eq!(selected.selected, [spells[1], trigger]);
    }
    branch(&mut g, Action::ConfirmStackPayments);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 8],
        },
    );
    branch(&mut g, Action::TapMana { card: forest });
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 8, 0],
        },
    );
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 8]);
    assert_eq!(remaining(&g), [trigger, spells[1], spells[2], spells[3]]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
}
#[test]
fn no_opposing_objects_creates_no_payment_prompt() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DENIAL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn locked_stack_payments_count_prior_contributions_before_selection() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DENIAL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let drum = put(&mut g, p, "Springleaf Drum", Zone::Battlefield);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let bears = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, victim, None);
    let id = g.state.stack.last().unwrap().id;
    act(&mut g, Action::Pass);
    let denial = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, denial, None);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
    let mut no_drum = g.clone();
    pair(&mut no_drum);
    reject(&mut no_drum, select(id));
    act(&mut g, Action::Pass);
    let green = [0, 0, 0, 0, 1, 0];
    let activate = g
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::AnnounceMana {card, production, ..}
            if *card == drum && (*production == green || *production == [0;6]))
        })
        .unwrap();
    branch(&mut g, activate);
    let mut spent = g.clone();
    let object = spent.object_ref(elf);
    branch(&mut spent, Action::ChooseAdditionalCost { object });
    pay(&mut spent);
    if matches!(spent.state.pending, Pending::EffectMana { .. }) {
        branch(&mut spent, Action::ChooseMana { production: green });
    }
    pair(&mut spent);
    reject(&mut spent, select(id));
    let object = g.object_ref(bears);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    if matches!(g.state.pending, Pending::EffectMana { .. }) {
        branch(&mut g, Action::ChooseMana { production: green });
    }
    pair(&mut g);
    branch(&mut g, select(id));
    branch(&mut g, Action::ConfirmStackPayments);
    branch(&mut g, Action::TapMana { card: elf });
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 4, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
}
