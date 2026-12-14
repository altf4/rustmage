//! The two faces link exact exiled cards to different objects and abilities.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const HOST: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealOpponentHandExileUntilSourceLeaves { kinds: 1 }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ActivationX,
            Instruction::CopyLinkedExiledCreatureAtChosenX,
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, until: impl Fn(&Game) -> bool) {
    for _ in 0..96 {
        if until(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("the expected game state was not reached");
}

fn activate(id: CardId, slot: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: slot,
        counter_payment: Counters::default(),
    }
}

fn activate_x(g: &mut Game, source: CardId, value: u32) {
    act(g, activate(source, 0));
    act(g, Action::ChooseX { value });
    pay(g);
}

fn choose_hand(g: &mut Game, id: CardId) {
    let object = Some(g.object_ref(id));
    act(g, Action::ChooseHandCard { object });
}

fn choose_exile(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::ChooseLinkedExile { object });
}

#[test]
fn a_departed_host_still_reveals_the_hand_and_a_phased_host_holds_its_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    let phase = put(&mut g, p, "Slip Out the Back", Zone::Hand);
    let bear = put(&mut g, q, "Bear Cub", Zone::Hand);
    let land = put(&mut g, q, "Island", Zone::Hand);
    cast(&mut g, host, None);
    reach(&mut g, |g| {
        g.on_battlefield(host) && g.state.pending == Pending::Priority && !g.state.stack.is_empty()
    });
    let mut gone = g.clone();
    cast(&mut gone, bounce, Some(Target::Card(host)));
    settle(&mut gone);
    assert_eq!(gone.object_view(host).zone, Zone::Hand);
    for id in [bear, land] {
        assert_eq!(gone.object_view(id).zone, Zone::Hand);
        assert!(gone.observe(p).known_hand.contains(&gone.object_ref(id)));
    }
    cast(&mut g, phase, Some(Target::Card(host)));
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    assert_eq!(g.object_view(host).zone, Zone::PhasedOut);
    assert_eq!(
        g.observe(p).hand_choice.unwrap().candidates,
        [g.object_ref(bear)]
    );
    let wrong = Some(g.object_ref(land));
    reject(&mut g, Action::ChooseHandCard { object: wrong });
    choose_hand(&mut g, bear);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    let unrelated = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    let removal = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(unrelated)));
    settle(&mut g);
    assert_eq!(g.object_view(unrelated).zone, Zone::Hand);
    assert_eq!(g.object_view(host).zone, Zone::PhasedOut);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    reach(&mut g, |g| {
        g.on_battlefield(host) && g.state.active == p && g.state.step == Step::Main1
    });
    let mana = put(&mut g, p, "Island", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: mana });
    cast(&mut g, bounce, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
}

#[test]
fn doubled_hand_exiles_are_chosen_on_resolution_and_stacked_x_abilities_keep_their_original_links()
{
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    put(
        &mut g,
        p,
        "Elesh Norn, Mother of Machines",
        Zone::Battlefield,
    );
    let host = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let a = put(&mut g, q, "Bear Cub", Zone::Hand);
    let b = put(&mut g, q, "Stormchaser Drake", Zone::Hand);
    let other = put(&mut g, q, "Divination", Zone::Hand);
    let unlinked = put(&mut g, q, "Bear Cub", Zone::Exile);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, host, None);
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    assert!(g.observe(p).known_hand.contains(&g.object_ref(other)));
    assert!(!g.observe(p).hand_choice.unwrap().optional);
    reject(&mut g, Action::ChooseHandCard { object: None });
    let invalid = Some(g.object_ref(other));
    reject(&mut g, Action::ChooseHandCard { object: invalid });
    choose_hand(&mut g, a);
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    choose_hand(&mut g, b);
    settle(&mut g);
    activate_x(&mut g, host, 1);
    settle(&mut g);
    assert_eq!(g.object_view(host).card, Card::GrizzlyBears);
    activate_x(&mut g, host, 2);
    activate_x(&mut g, host, 2);
    assert_eq!(g.state.stack.len(), 2);
    assert!(
        g.state
            .stack
            .iter()
            .all(|s| s.x == Some(2) && s.targets.is_empty())
    );
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::LinkedExile { .. })
    });
    let invalid = g.object_ref(unlinked);
    reject(&mut g, Action::ChooseLinkedExile { object: invalid });
    reject(&mut g, Action::ChooseOptional { accept: false });
    let saved = g.snapshot();
    let choice = Action::ChooseLinkedExile {
        object: g.object_ref(a),
    };
    let rev = g.revision();
    let i = g.legal_actions().iter().position(|a| *a == choice).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, rev, i).unwrap();
    act(&mut g, choice);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.object_view(host).card, g.object_view(a).card);
    reject(&mut g, activate(host, 0));
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::LinkedExile { .. })
    });
    choose_exile(&mut g, b);
    settle(&mut g);
    assert!(g.object_view(host).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&g, host), (2, 1));
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    let old_host = g.object_ref(host);
    cast(&mut g, bounce, Some(Target::Card(host)));
    settle(&mut g);
    assert_ne!(g.object_ref(host), old_host);
    assert_eq!(g.object_view(host).card, Card::GrizzlyBears);
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(b).zone, Zone::Hand);
    assert_eq!(g.object_view(unlinked).zone, Zone::Exile);
    indexed.restore(&saved).unwrap();
    choose_exile(&mut indexed, b);
    assert!(
        indexed
            .object_view(host)
            .keywords
            .contains(Keywords::FLYING)
    );
}

const FRONT: Card = Card::from_catalogue_id(8853);
const WALKER: Card = Card::from_catalogue_id(8854);
const EMBLEM: Card = Card::from_catalogue_id(5338);
const EMBLEM_RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemPlaySourceExilesAnyColor],
    }],
    ..CardRules::EMPTY
};

const fn loyalty(
    delta: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(delta),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

const WALKER_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        linked_exile_emblem_as_enters: Some(EMBLEM),
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Each,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
        ),
        loyalty(
            -3,
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 17,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[
                Instruction::ExileTargetsRemember,
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::ExileGraveyardRememberCards(PlayerSet::Each),
                Instruction::GrantRememberedExilesToEntryEmblem,
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 3, 0, 0])),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

fn cast_walker(g: &mut Game, walker: CardId) -> EntryEmblemLink {
    let player = g.actor().unwrap();
    act(g, Action::AnnounceBack { card: walker });
    pay(g);
    let previous = g.observe(player).entry_emblems.len();
    reach(g, |g| g.on_battlefield(walker));
    assert_eq!(g.object_view(walker).card, WALKER);
    assert!(g.state.stack.is_empty());
    let observed = g.observe(player).entry_emblems;
    assert_eq!(observed.len(), previous + 1);
    let link = *observed.last().unwrap();
    assert_eq!(link.source, g.object_ref(walker));
    for viewer in [player, player.other()] {
        let view = g.observe(viewer);
        assert!(view.entry_emblems.contains(&link));
        let emblem = view
            .objects
            .iter()
            .find(|o| o.id == link.emblem.card)
            .unwrap();
        assert_eq!(
            (emblem.zone, emblem.card, emblem.controller),
            (Zone::Command, EMBLEM, player)
        );
    }
    link
}

fn use_loyalty(g: &mut Game, walker: CardId, slot: u16, target: Option<CardId>) {
    act(g, activate(walker, slot));
    if let Some(card) = target {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(g);
    }
}

fn allows(g: &Game, link: EntryEmblemLink, player: Player, card: CardId) -> bool {
    g.observe(player).exile_permissions.iter().any(|row| {
        row.source == Some(link.emblem)
            && row.object == g.object_ref(card)
            && row.player == player
            && row.expiry == ExilePlayExpiry::WhileSourceEmblem
            && row.spend_any_color
            && !row.spend_any_mana
    })
}

#[test]
fn the_entering_face_creates_its_emblem_immediately_and_each_new_incarnation_gets_its_own_exiles() {
    let _rules = fixture_rules::activate(&[
        (FRONT, &HOST),
        (WALKER, &WALKER_RULES),
        (EMBLEM, &EMBLEM_RULES),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let walker = spawn(&mut g, p, FRONT, Zone::Hand);
    let enemy = put(&mut g, q, "Grizzly Bears", Zone::Hand);
    let mut front = g.clone();
    cast(&mut front, walker, None);
    reach(&mut front, |g| g.observe(p).hand_choice.is_some());
    choose_hand(&mut front, enemy);
    settle(&mut front);
    assert!(front.observe(p).entry_emblems.is_empty());
    assert!(front.observe(p).exile_permissions.is_empty());
    let old = cast_walker(&mut g, walker);
    let land = put(&mut g, p, "Island", Zone::Library);
    let shock = put(&mut g, q, "Shock", Zone::Library);
    let bounce = put(&mut g, p, "Into the Roil", Zone::Hand);
    let unrelated = put(&mut g, q, "Island", Zone::Exile);
    use_loyalty(&mut g, walker, 0, None);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 7);
    act(&mut g, Action::AnnounceCast { card: bounce });
    act(&mut g, Action::ChooseKicker { pay: false });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Hand);
    assert_eq!(g.object_view(walker).card, FRONT);
    for id in [land, shock] {
        assert!(allows(&g, old, p, id));
        assert!(
            g.observe(q)
                .objects
                .iter()
                .any(|o| o.id == id && o.zone == Zone::Exile)
        );
    }
    reject(&mut g, Action::PlayLand { card: unrelated });
    let fresh = cast_walker(&mut g, walker);
    assert_ne!(fresh.source, old.source);
    assert_ne!(fresh.emblem, old.emblem);
    assert!(!allows(&g, fresh, p, shock));
    let different = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    use_loyalty(&mut g, walker, 1, Some(different));
    settle(&mut g);
    assert!(allows(&g, fresh, p, different));
    assert!(!allows(&g, old, p, different));
    let mut timing = g.clone();
    act(&mut timing, Action::Pass);
    reject(&mut timing, Action::AnnounceExile { card: shock });
    reach(&mut timing, |g| {
        g.state.active == q && g.state.step == Step::Main1
    });
    act(&mut timing, Action::Pass);
    assert_eq!(timing.actor().unwrap(), p);
    reject(&mut timing, Action::PlayLand { card: land });
    reject(&mut timing, Action::AnnounceExile { card: different });
    let mana = put(&mut timing, p, "Forest", Zone::Battlefield);
    act(&mut timing, Action::TapMana { card: mana });
    act(&mut timing, Action::AnnounceExile { card: shock });
    act(
        &mut timing,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay(&mut timing);
    assert_eq!(
        timing.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 0, 1, 0]
    );
    settle(&mut timing);
    assert_eq!(timing.state.players[q.index()].life, 18);
    act(&mut g, Action::PlayLand { card: land });
    assert!(g.on_battlefield(land));
    let second = put(&mut g, p, "Forest", Zone::Hand);
    reject(&mut g, Action::PlayLand { card: second });
}

#[test]
fn a_stolen_walkers_emblem_stays_with_its_creator_and_a_modal_land_uses_one_normal_play() {
    let rules = fixture_rules::activate(&[(WALKER, &WALKER_RULES), (EMBLEM, &EMBLEM_RULES)]);
    let modal = Card::from_name("Bear Cub").unwrap();
    let land = Card::from_name("Rogue's Passage").unwrap();
    rules.pair_faces(modal, land);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let walker = spawn(&mut g, p, FRONT, Zone::Hand);
    let link = cast_walker(&mut g, walker);
    let creature = spawn(&mut g, q, modal, Zone::Battlefield);
    let wrong = put(&mut g, p, "Forest", Zone::Battlefield);
    let steal = put(&mut g, q, "Confiscate", Zone::Hand);
    reach(&mut g, |g| {
        g.state.active == q && g.state.step == Step::Main1
    });
    for _ in 0..6 {
        let island = put(&mut g, q, "Island", Zone::Battlefield);
        act(&mut g, Action::TapMana { card: island });
    }
    cast(&mut g, steal, Some(Target::Card(walker)));
    settle(&mut g);
    assert_eq!(g.object_view(walker).controller, q);
    act(&mut g, activate(walker, 1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut g);
    }
    let mut fizzle = g.clone();
    let island = put(&mut fizzle, q, "Island", Zone::Battlefield);
    act(&mut fizzle, Action::TapMana { card: island });
    let rescue = put(&mut fizzle, q, "Unsummon", Zone::Hand);
    cast(&mut fizzle, rescue, Some(Target::Card(creature)));
    settle(&mut fizzle);
    assert_eq!(fizzle.object_view(creature).zone, Zone::Hand);
    assert!(fizzle.observe(p).exile_permissions.is_empty());
    settle(&mut g);
    assert!(allows(&g, link, p, creature));
    assert!(!allows(&g, link, q, creature));
    reject(&mut g, Action::PlayLandBack { card: creature });
    reach(&mut g, |g| {
        g.state.active == p && g.state.step == Step::Main1
    });
    let action = Action::PlayLandBack { card: creature };
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let position = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(p, indexed.revision(), position)
        .unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(
        (
            g.object_view(creature).card,
            g.object_view(creature).controller,
            g.object_view(creature).owner
        ),
        (land, p, q)
    );
    let another = put(&mut g, p, "Forest", Zone::Hand);
    reject(&mut g, Action::PlayLand { card: another });
    indexed.restore(&saved).unwrap();
    let other_land = put(&mut indexed, p, "Island", Zone::Hand);
    act(&mut indexed, Action::PlayLand { card: other_land });
    reject(&mut indexed, Action::PlayLandBack { card: creature });
    assert_eq!(indexed.object_view(creature).zone, Zone::Exile);
}

#[test]
fn the_last_loyalty_cost_can_exile_the_walker_itself_and_colorless_still_requires_colorless_mana() {
    const LOYALTY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 64,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Loyalty,
                amount: 3,
            }],
        ),
        ..CardRules::EMPTY
    };
    const COLORLESS: ManaCost = ManaCost {
        colored: [0, 0, 0, 0, 0, 1],
        generic: 0,
    };
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            cost_alternatives: &[COLORLESS],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let angel = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (WALKER, &WALKER_RULES),
        (EMBLEM, &EMBLEM_RULES),
        (Card::Divination, &LOYALTY),
        (angel, &CREATURE),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let walker = spawn(&mut g, p, FRONT, Zone::Hand);
    let link = cast_walker(&mut g, walker);
    reject(&mut g, activate(walker, 2));
    let boost = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(walker)));
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 8);
    let foreign = spawn(&mut g, q, angel, Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let unrelated = put(&mut g, q, "Grizzly Bears", Zone::Exile);
    let mut empty = g.clone();
    let replacement = put(&mut empty, p, "Rest in Peace", Zone::Hand);
    cast(&mut empty, replacement, None);
    settle(&mut empty);
    empty.state.players[p.index()].mana = [0; 6];
    use_loyalty(&mut empty, walker, 2, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(walker).zone, Zone::Exile);
    assert!(empty.observe(p).exile_permissions.is_empty());
    assert_eq!(empty.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
    g.state.players[p.index()].mana = [0; 6];
    use_loyalty(&mut g, walker, 2, None);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    assert_ne!(g.object_ref(walker), link.source);
    settle(&mut g);
    for id in [walker, boost, foreign, land] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert!(allows(&g, link, p, id));
    }
    assert!(!allows(&g, link, p, unrelated));
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
    reject(&mut g, Action::AnnounceExile { card: foreign });
    let mana_land = put(&mut g, p, "Wastes", Zone::Battlefield);
    choose(&mut g, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 0, 0, 0, 0, 1], ..
    } if *card == mana_land)
    });
    act(&mut g, Action::AnnounceExile { card: foreign });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        let choice = g
            .observe(p)
            .cost_choices
            .iter()
            .find(|c| c.cost == COLORLESS)
            .unwrap()
            .index;
        act(&mut g, Action::ChooseSpellCost { cost: choice });
    }
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 0, 0, 1]
    );
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(foreign).zone,
            g.object_view(foreign).controller,
            g.object_view(foreign).owner
        ),
        (Zone::Battlefield, p, q)
    );
}
