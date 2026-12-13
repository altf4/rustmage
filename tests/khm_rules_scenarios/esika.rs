//! Legendary status and controller are live when Esika grants vigilance and a mana ability.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ANY: ManaProduction = ManaProduction::any_color(1);
const MANA: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ANY)],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const GOD: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[MANA],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(ANY),
        ],
    }],
    ..CardRules::EMPTY
};
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const LEGEND: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedLegendary],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
        ..MANA
    }],
    ..CardRules::EMPTY
};
const CONTROL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};

fn tap(source: ObjectRef, card: CardId, production: Mana) -> Action {
    Action::TapGrantedMana {
        card,
        grantor: source,
        production,
    }
}
fn vigilant(g: &Game, card: CardId) -> bool {
    g.object_view(card).keywords.contains(Keywords::VIGILANCE)
}

#[test]
fn a_new_legend_gains_vigilance_immediately_and_eligible_legends_can_tap_for_each_color() {
    let provider = Card::from_name("Syr Ginger, the Meal Ender").unwrap();
    let _scope = fixture_rules::activate(&[(provider, &GOD)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let god = spawn(&mut g, p, provider, Zone::Battlefield);
    let source = g.object_ref(god);
    let ally = put(&mut g, p, "Fynn, the Fangbearer", Zone::Battlefield);
    let enemy = put(&mut g, q, "Fynn, the Fangbearer", Zone::Battlefield);
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let noncreature = put(&mut g, p, "Mox Jasper", Zone::Battlefield);
    let newcomer = put(&mut g, p, "Krenko, Mob Boss", Zone::Hand);
    cast(&mut g, newcomer, None);
    settle(&mut g);
    assert!(vigilant(&g, god) && vigilant(&g, ally) && vigilant(&g, newcomer));
    for id in [ordinary, enemy, noncreature] {
        assert!(!vigilant(&g, id));
    }
    for id in [god, ordinary, enemy, noncreature, newcomer] {
        reject(&mut g, tap(source, id, BLUE));
    }
    assert!(g.object_view(newcomer).summoning_sick);
    for color in 0..5 {
        let mut mana = [0; 6];
        mana[color] = 1;
        let mut branch = g.clone();
        let existing = branch.state.players[p.index()].mana;
        act(&mut branch, tap(source, ally, mana));
        assert!(branch.object_view(ally).tapped);
        assert_eq!(
            branch.state.players[p.index()].mana[color],
            existing[color] + 1
        );
    }
    reject(&mut g, tap(source, ally, [0, 0, 0, 0, 0, 1]));
    let vigilance_attack = [god, ally];
    for _ in 0..20 {
        if g.state.pending == Pending::Attackers {
            break;
        }
        act(&mut g, Action::Pass);
    }
    for card in vigilance_attack {
        act(&mut g, Action::Attack { card });
    }
    for &card in &vigilance_attack {
        assert!(!g.object_view(card).tapped);
    }
    act(&mut g, Action::FinishAttackers);
    if g.actor() == Some(q) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, tap(source, ally, BLUE));
    assert!(g.object_view(ally).tapped);
    assert!(g.state.attackers.iter().any(|a| a.card == ally));
}

#[test]
fn losing_legendary_during_mana_production_changes_which_payment_orders_finish() {
    let provider = Card::from_name("Syr Ginger, the Meal Ender").unwrap();
    let aura = Card::from_name("Pacifism").unwrap();
    let _scope = fixture_rules::activate(&[(provider, &GOD), (aura, &LEGEND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let god = spawn(&mut g, p, provider, Zone::Battlefield);
    let source = g.object_ref(god);
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enchantment = spawn(&mut g, p, aura, Zone::Hand);
    let spell = put(&mut g, p, "Lightning Strike", Zone::Hand);
    let printed = Action::ActivateMana {
        payment: [0; 6],
        card: god,
        ability: 0,
        counter_payment: Counters::default(),
        production: BLUE,
    };
    // Tap the provider first so the subsequent cast must use its granted mana ability.
    act(&mut g, printed);
    assert!(!vigilant(&g, ally));
    cast(&mut g, enchantment, Some(Target::Card(ally)));
    settle(&mut g);
    assert!(vigilant(&g, ally));
    // The Aura spent the starting white mana and the blue from the provider.
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let sacrifice = Action::ActivateMana {
        payment: [0; 6],
        card: enchantment,
        ability: 0,
        counter_payment: Counters::default(),
        production: BLUE,
    };
    let mut loss = g.clone();
    act(&mut loss, sacrifice.clone());
    assert_eq!(loss.object_view(enchantment).zone, Zone::Graveyard);
    assert!(!vigilant(&loss, ally));
    reject(&mut loss, tap(source, ally, RED));
    reject(&mut loss, Action::AnnounceCast { card: spell });

    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(&mut g, sacrifice.clone());
    let action = tap(source, ally, RED);
    let saved = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert!(!indexed.object_view(ally).tapped);
    act(&mut g, sacrifice);
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 1, 0, 1, 0, 0]
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert!(!vigilant(&g, ally));
}

#[test]
fn the_grants_follow_the_providers_current_controller_and_disappear_when_its_abilities_are_removed()
{
    let provider = Card::from_name("Syr Ginger, the Meal Ender").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(provider, &GOD), (opt, &CONTROL)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let god = spawn(&mut g, p, provider, Zone::Battlefield);
    let source = g.object_ref(god);
    let ally = put(&mut g, p, "Fynn, the Fangbearer", Zone::Battlefield);
    let enemy = put(&mut g, q, "Krenko, Mob Boss", Zone::Battlefield);
    let theft = spawn(&mut g, q, opt, Zone::Hand);
    let suppress = put(&mut g, q, "Witness Protection", Zone::Hand);
    let mut blank = g.clone();
    // This Aura can be cast during its owner's following main phase.
    for _ in 0..80 {
        if blank.state.active == q && blank.state.step == Step::Main1 && blank.actor() == Some(q) {
            break;
        }
        choose(&mut blank, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    blank.state.players[q.index()].mana = BLUE;
    cast(&mut blank, suppress, Some(Target::Card(god)));
    settle(&mut blank);
    assert!(!vigilant(&blank, god) && !vigilant(&blank, ally));
    if blank.actor() == Some(q) {
        act(&mut blank, Action::Pass);
    }
    reject(&mut blank, tap(source, ally, BLUE));

    act(&mut g, Action::Pass);
    cast(&mut g, theft, Some(Target::Card(god)));
    settle(&mut g);
    assert_eq!(g.object_view(god).controller, q);
    assert!(!vigilant(&g, ally));
    assert!(vigilant(&g, enemy));
    if g.actor() == Some(p) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, tap(source, enemy, RED));
    assert!(g.object_view(enemy).tapped);
}
