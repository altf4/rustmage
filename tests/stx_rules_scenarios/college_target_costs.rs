//! Target-conditional prices on the spell's caster and on an exact grant.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DISCOUNT_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControlledSpellsTargetingCreatureReduction(2)],
}];
const DISCOUNT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: DISCOUNT_GROUPS,
    extras: &CardExtras {
        static_ability_groups: DISCOUNT_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const VARIABLE_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: 2,
        }),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1))],
    ),
    ..CardRules::EMPTY
};
const GRAVE_SPELL: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 4 | 8,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const HIGHER_PRICE: CardRules = CardRules {
    effect: Effect::Spell(
        one(GRAVE_SPELL),
        &[Instruction::GrantTargetedGraveyardCastUnlessOwnCreature { increase: 8 }],
    ),
    ..CardRules::EMPTY
};
const NORMAL_PRICE: CardRules = CardRules {
    effect: Effect::Spell(
        one(GRAVE_SPELL),
        &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
    ),
    ..CardRules::EMPTY
};

fn pick(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
}

fn route(g: &Game, spell: CardId, permission: u64) -> Action {
    Action::AnnounceGraveyardPaid {
        object: g.object_ref(spell),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn a_creature_target_reduces_the_cast_once_per_active_provider() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Ghost Vacuum").unwrap(), &DISCOUNT),
        (
            Card::from_name("Burn the Accursed").unwrap(),
            &VARIABLE_TARGETS,
        ),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Burn the Accursed", Zone::Hand); // 4R
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
    put(&mut g, p.other(), "Ghost Vacuum", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[p.index()].mana[5] = 2;
    let mut stacked = g.clone();
    put(&mut stacked, p, "Ghost Vacuum", Zone::Battlefield);
    stacked.state.players[p.index()].mana[5] = 0;
    act(&mut stacked, Action::AnnounceCast { card: spell });
    pick(&mut stacked, Target::Card(other));
    act(&mut stacked, Action::FinishTargets);
    act(
        &mut stacked,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut stacked);
    assert_eq!(stacked.object_view(other).damage, 1);

    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::FinishTargets);
    let mut mixed = g.clone();
    pick(&mut mixed, Target::Player(p));
    reject(&mut mixed, Action::FinishTargets);
    reject(
        &mut mixed,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pick(&mut mixed, Target::Card(other));
    act(
        &mut mixed,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut mixed);
    assert_eq!(mixed.state.players[p.index()].life, 19);
    assert_eq!(mixed.object_view(other).damage, 1);

    pick(&mut g, Target::Card(own));
    pick(&mut g, Target::Card(other));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(own).damage, 1);
    assert_eq!(g.object_view(other).damage, 1);
}

#[test]
fn exact_graveyard_approval_prices_only_its_own_cast_and_friendly_creature_targets() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &HIGHER_PRICE),
        (Card::from_name("Consider").unwrap(), &NORMAL_PRICE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let friendly = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Graveyard);
    let grant = put(&mut g, p, "Opt", Zone::Hand);
    let second = put(&mut g, p, "Consider", Zone::Hand);
    cast(&mut g, grant, Some(Target::Card(spell)));
    settle(&mut g);
    cast(&mut g, second, Some(Target::Card(spell)));
    settle(&mut g);
    let grants = g.observe(p).paid_graveyard_cast_permissions;
    let high = route(&g, spell, grants[0].id);
    let ordinary = route(&g, spell, grants[1].id);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let checkpoint = g.snapshot();

    let mut direct = g.clone();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == high).unwrap();
    act(&mut direct, high.clone());
    indexed.apply_index(p, g.revision(), index).unwrap();
    assert_eq!(direct.snapshot(), indexed.snapshot());
    reject(
        &mut direct,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    reject(
        &mut direct,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    pick(&mut direct, Target::Card(friendly));
    act(
        &mut direct,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut direct);
    assert_eq!(direct.object_view(friendly).damage, 2);
    assert_eq!(direct.object_view(spell).zone, Zone::Exile);

    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, ordinary);
    pick(&mut indexed, Target::Card(enemy));
    act(
        &mut indexed,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut indexed);
    assert_eq!(indexed.object_view(enemy).damage, 2);

    g.state.players[p.index()].mana[5] = 8;
    act(&mut g, high);
    pick(&mut g, Target::Player(p.other()));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 8],
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

#[test]
fn a_targetless_graveyard_spell_needs_the_full_route_surcharge() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &HIGHER_PRICE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let draw = put(&mut g, p, "Divination", Zone::Graveyard);
    let grant = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, grant, Some(Target::Card(draw)));
    settle(&mut g);
    let permission = g.observe(p).paid_graveyard_cast_permissions[0].id;
    let announce = route(&g, draw, permission);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 9];
    reject(&mut g, announce.clone());
    g.state.players[p.index()].mana[5] = 10;
    act(&mut g, announce);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 10],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}
