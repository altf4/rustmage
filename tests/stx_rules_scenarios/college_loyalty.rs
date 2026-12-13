use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ACT: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    targets: TargetPlan::NONE,
    program: &[],
};
const fn loyalty(value: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(value),
        ..ActivationCost::ZERO
    }
}
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities],
    }],
    activated: &[
        ActivatedAbility {
            cost: loyalty(2),
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            ..ACT
        },
        ActivatedAbility {
            cost: loyalty(0),
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            ],
            ..ACT
        },
        ActivatedAbility {
            cost: loyalty(-8),
            program: &[
                Instruction::CaptureSearchResult,
                Instruction::SearchSharingSourceColor {
                    kinds: 12,
                    destination: SearchDestination::Exile,
                },
                Instruction::CastExiledSearchResultFreeUpTo(u64::MAX),
            ],
            ..ACT
        },
        ACT,
    ],
    ..CardRules::EMPTY
};
const WALKER: TargetPlan = one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 64,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        WALKER,
        &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
    ),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: loyalty(1),
        program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
        ..ACT
    }],
    ..CardRules::EMPTY
};
const RECOLOR: CardRules = CardRules {
    effect: Effect::Spell(
        WALKER,
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(16),
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const FOUND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn walker(g: &mut Game, p: Player, name: &str, counters: u64) -> CardId {
    let id = put(g, p, name, Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, counters);
    id
}
fn rows(g: &Game, id: CardId) -> Vec<InheritedAbilityView> {
    g.observe(Player::P0)
        .inherited_abilities
        .into_iter()
        .filter(|row| row.source == g.object_ref(id))
        .collect()
}
fn inherited(g: &Game, id: CardId, definition: Card, ability: u16) -> Action {
    let row = rows(g, id)
        .into_iter()
        .find(|row| row.definition == definition && row.ability == ability)
        .unwrap();
    Action::AnnounceInheritedAbility {
        source: row.source,
        slot: row.slot,
        counter_payment: Counters::default(),
    }
}
fn resolve_top(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn sharing_uses_effective_loyalty_abilities_and_each_recipients_own_activation_limit_and_counters()
{
    let p = Player::P0;
    let provider = named("Mordenkainen");
    let grant = named("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PROVIDER), (grant, &GRANT)]);
    let mut g = scenario(p);
    let donor = walker(&mut g, p, "Mordenkainen", 4);
    let first = walker(&mut g, p, "Lolth, Spider Queen", 7);
    let second = walker(&mut g, p, "Karn, Living Legacy", 3);
    let enemy = walker(&mut g, p.other(), "Zariel, Archduke of Avernus", 5);
    let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    for id in [donor, enemy, creature] {
        assert!(rows(&g, id).is_empty());
    }
    for id in [first, second] {
        let mut fields = rows(&g, id)
            .into_iter()
            .map(|r| (r.donor, r.definition, r.ability))
            .collect::<Vec<_>>();
        fields.sort_by_key(|r| r.2);
        assert_eq!(
            fields,
            [
                (g.object_ref(donor), provider, 0),
                (g.object_ref(donor), provider, 1),
                (g.object_ref(donor), provider, 2)
            ]
        );
    }
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(donor)));
    settle(&mut g);
    let fourth = inherited(&g, first, grant, 0);
    let x = inherited(&g, second, provider, 1);
    let mut departed = g.clone();
    departed.move_object(donor, Zone::Exile);
    reject(&mut departed, fourth.clone());
    let snapshot = g.snapshot();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &fourth).unwrap();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, fourth);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert_eq!(indexed.counter_count(first, CounterKind::Loyalty), 7);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 25);
    assert_eq!(g.counter_count(first, CounterKind::Loyalty), 8);
    assert_eq!(g.counter_count(donor, CounterKind::Loyalty), 4);
    let denied = inherited(&g, first, provider, 0);
    reject(&mut g, denied);
    act(&mut g, x);
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 4 });
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(second, CounterKind::Loyalty), 1);
    assert_eq!(g.state.players[p.index()].life, 27);
}

#[test]
fn the_activated_recipient_supplies_its_current_or_last_colors_for_a_private_search_and_exact_free_offer()
 {
    let p = Player::P0;
    let provider = named("Mordenkainen");
    let _rules = fixture_rules::activate(&[
        (provider, &PROVIDER),
        (named("Opt"), &RECOLOR),
        (named("Giant Growth"), &FOUND),
    ]);
    let mut g = scenario(p);
    walker(&mut g, p, "Mordenkainen", 4);
    let recipient = walker(&mut g, p, "Lolth, Spider Queen", 9);
    let gray = walker(&mut g, p, "Karn, Living Legacy", 9);
    let green = put(&mut g, p, "Giant Growth", Zone::Library);
    let black = put(&mut g, p, "Murder", Zone::Library);
    let blue = put(&mut g, p, "Negate", Zone::Library);
    let green_creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let recolor = put(&mut g, p, "Opt", Zone::Hand);
    let mut empty = g.clone();
    let no_color = inherited(&empty, gray, provider, 2);
    act(&mut empty, no_color);
    pay(&mut empty);
    resolve_top(&mut empty);
    for id in [green, black, blue, green_creature] {
        reject(&mut empty, Action::ChooseSearch { card: id });
    }
    act(&mut empty, Action::FinishSearch);
    settle(&mut empty);
    let search = inherited(&g, recipient, provider, 2);
    act(&mut g, search);
    pay(&mut g);
    assert_eq!(g.counter_count(recipient, CounterKind::Loyalty), 1);
    let mut original = g.clone();
    resolve_top(&mut original);
    assert!(
        original
            .legal_actions()
            .contains(&Action::ChooseSearch { card: black })
    );
    reject(&mut original, Action::ChooseSearch { card: blue });
    reject(&mut original, Action::ChooseSearch { card: green });
    cast(&mut g, recolor, Some(Target::Card(recipient)));
    resolve_top(&mut g);
    assert_eq!(g.object_view(recipient).colors, 16);
    let mut live = g.clone();
    resolve_top(&mut live);
    assert!(
        live.legal_actions()
            .contains(&Action::ChooseSearch { card: green })
    );
    g.move_object(recipient, Zone::Graveyard);
    resolve_top(&mut g);
    assert!(g.observe(p).search_choice.is_some());
    assert!(g.observe(p.other()).search_choice.is_none());
    for id in [blue, black, green_creature] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    act(&mut g, Action::ChooseSearch { card: green });
    act(&mut g, Action::FinishSearch);
    let exact = g.object_ref(green);
    assert_eq!(g.object_view(green).zone, Zone::Exile);
    assert!(g.observe(p.other()).objects.iter().any(|o| o.id == green));
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(decline.object_view(green).zone, Zone::Exile);
    let mana = g.state.players[p.index()].mana;
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object: exact,
            face: CastFace::Normal,
        },
    );
    pay(&mut g);
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, mana);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.object_view(green).zone, Zone::Graveyard);
}

const TWICE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyTwice],
    }],
    activated: &[ActivatedAbility {
        cost: loyalty(1),
        program: &[],
        ..ACT
    }],
    ..CardRules::EMPTY
};

#[test]
fn borrowed_and_native_loyalty_abilities_share_the_recipients_two_activation_allowance() {
    let p = Player::P0;
    let provider = named("Mordenkainen");
    let _rules = fixture_rules::activate(&[
        (provider, &PROVIDER),
        (named("Karn, Living Legacy"), &TWICE),
    ]);
    let mut g = scenario(p);
    let donor = walker(&mut g, p, "Mordenkainen", 4);
    let recipient = walker(&mut g, p, "Karn, Living Legacy", 5);
    let add = inherited(&g, recipient, provider, 0);
    act(&mut g, add.clone());
    pay(&mut g);
    settle(&mut g);
    let own = Action::AnnounceActivate {
        card: recipient,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let x = inherited(&g, recipient, provider, 1);
    assert_eq!(g.counter_count(recipient, CounterKind::Loyalty), 7);
    for (second, expected) in [(add.clone(), 9), (own.clone(), 8), (x.clone(), 5)] {
        let mut branch = g.clone();
        act(&mut branch, second);
        if branch.source_counter_choice().is_some() {
            act(&mut branch, Action::ChooseSourceCounterAmount { amount: 2 });
        }
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(recipient, CounterKind::Loyalty),
            expected
        );
        assert_eq!(branch.counter_count(donor, CounterKind::Loyalty), 4);
        for denied in [&own, &add, &x] {
            reject(&mut branch, denied.clone());
        }
    }
}
