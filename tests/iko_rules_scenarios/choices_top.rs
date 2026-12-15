//! Private top-library decisions, simultaneous hand splits and attacking entries.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn look(
    look: u16,
    count: LibrarySelectionCount,
    filter: LibrarySelectionFilter,
    destination: LibraryPickDestination,
    remainder: LibraryRemainder,
) -> Instruction {
    Instruction::SelectLibraryTo(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            look,
            count,
            filter,
            optional: true,
            reveal: false,
            remainder,
        },
        look: LibraryLook::Fixed(look),
        destination,
        public: false,
        maximum_mana_value: None,
    })
}

const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            look(
                5,
                LibrarySelectionCount::All,
                LibrarySelectionFilter::Permanent,
                LibraryPickDestination::Battlefield,
                LibraryRemainder::HandWithBattlefieldEntries,
            ),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
fn start(g: &mut Game, p: Player, count: usize) -> CardId {
    let spell = put(g, p, "Divination", Zone::Hand);
    cast(g, spell, None);
    resolve(g);
    assert_eq!(
        g.observe(p).library_selection.unwrap().remaining.len(),
        count
    );
    assert!(g.observe(p.other()).library_selection.is_none());
    spell
}

#[test]
fn only_unchosen_cards_go_to_hand_when_an_aura_has_no_existing_recipient() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SPLIT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let deeper = put(&mut g, p, "Bear Cub", Zone::Library);
    let hidden = put(&mut g, p, "Hill Giant", Zone::Library);
    let instant = put(&mut g, p, "Negate", Zone::Library);
    let creature = put(&mut g, p, "Novice Inspector", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    let aura = put(&mut g, p, "Pacifism", Zone::Library);
    let original = g.object_ref(aura);
    let spell = start(&mut g, p, 5);
    reject(&mut g, Action::SelectLibrary { card: deeper });
    reject(&mut g, Action::SelectLibrary { card: instant });
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.hand_count(p), 5);
    assert!(decline.observe(p.other()).known_hand.is_empty());
    assert_eq!(decline.top_library_card(p), Some(deeper));
    for card in [creature, land, aura] {
        act(&mut g, Action::SelectLibrary { card });
        assert!(g.observe(p.other()).library_selection.is_none());
    }
    branch(&mut g, Action::FinishLibrarySelection);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, creature);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert_eq!(g.top_library_card(p), Some(aura));
    assert_eq!(g.object_ref(aura), original);
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        original
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    for id in [hidden, instant] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(!g.observe(p.other()).known_hand.contains(&g.object_ref(id)));
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn private_split_presents_the_same_decision_with_no_eligible_cards() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SPLIT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    for _ in 0..5 {
        put(&mut g, p, "Negate", Zone::Library);
    }
    let spell = start(&mut g, p, 5);
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, Action::FinishLibrarySelection]
    );
    branch(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.hand_count(p), 5);
    assert!(g.observe(p.other()).known_hand.is_empty());
}

const NONHUMAN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[look(
            5,
            LibrarySelectionCount::Fixed(1),
            LibrarySelectionFilter::AllOf(&[
                LibrarySelectionFilter::Kinds(1),
                LibrarySelectionFilter::NonSubtype("Human"),
            ]),
            LibraryPickDestination::Battlefield,
            LibraryRemainder::BottomRandom,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn private_nonhuman_selection_excludes_changelings_and_leaves_the_sixth_card_on_top() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &NONHUMAN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let deeper = put(&mut g, p, "Hill Giant", Zone::Library);
    let cards = [
        "Forest",
        "Novice Inspector",
        "Three Tree Mascot",
        "Negate",
        "Bear Cub",
    ]
    .map(|name| put(&mut g, p, name, Zone::Library));
    start(&mut g, p, 5);
    for &card in cards[..4].iter().chain([&deeper]) {
        reject(&mut g, Action::SelectLibrary { card });
    }
    for accept in [true, false] {
        let mut child = g.clone();
        if accept {
            act(&mut child, Action::SelectLibrary { card: cards[4] });
        }
        branch(&mut child, Action::FinishLibrarySelection);
        settle(&mut child);
        assert_eq!(child.top_library_card(p), Some(deeper));
        assert_eq!(
            child.object_view(cards[4]).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Library
            }
        );
        assert!(child.observe(p.other()).known_hand.is_empty());
    }
}

const TOP_LAND: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LookTopMayPutLandOntoBattlefieldElseHand],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn land_or_hand_activation_is_private_and_does_not_spend_a_land_play() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TOP_LAND)]);
    let p = Player::P1;
    for (name, land) in [("Island", true), ("Shock", false)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let top = put(&mut g, p, name, Zone::Library);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut g);
        assert!(g.object_view(source).tapped);
        resolve(&mut g);
        assert!(g.observe(p.other()).library_selection.is_none());
        let mut hand = g.clone();
        branch(&mut hand, Action::FinishLibrarySelection);
        settle(&mut hand);
        assert_eq!(hand.object_view(top).zone, Zone::Hand);
        assert!(hand.observe(p.other()).known_hand.is_empty());
        if land {
            act(&mut g, Action::SelectLibrary { card: top });
            branch(&mut g, Action::FinishLibrarySelection);
            settle(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Battlefield);
            assert!(!g.state.land_played);
        } else {
            reject(&mut g, Action::SelectLibrary { card: top });
        }
    }
}

const ATTACK: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Human",
            exclude: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            look(
                6,
                LibrarySelectionCount::Fixed(1),
                LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(1),
                    LibrarySelectionFilter::Subtype("Human"),
                ]),
                LibraryPickDestination::BattlefieldTappedAttacking,
                LibraryRemainder::BottomRandom,
            ),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::INDESTRUCTIBLE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_nonhuman_attacker_gets_a_separate_look_and_the_entrant_can_attack_a_new_defender() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Novice Inspector").unwrap(), &ATTACK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let attacks = [
        "Novice Inspector",
        "Three Tree Mascot",
        "Bear Cub",
        "Hill Giant",
    ]
    .map(|name| put(&mut g, p, name, Zone::Battlefield));
    let second = put(&mut g, p, "Novice Inspector", Zone::Library);
    for _ in 0..4 {
        put(&mut g, p, "Island", Zone::Library);
    }
    let wrong = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let entrant = put(&mut g, p, "Three Tree Mascot", Zone::Library);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in attacks {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    assert_eq!(g.state.stack.len(), 2);
    resolve(&mut g);
    assert_eq!(g.observe(p).library_selection.unwrap().remaining.len(), 6);
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: wrong });
    reject(&mut g, Action::SelectLibrary { card: second });
    act(&mut g, Action::SelectLibrary { card: entrant });
    act(&mut g, Action::FinishLibrarySelection);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    branch(&mut g, Action::ChooseEntryAttackingDefender { defender });
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.declared_attackers_this_turn(p), 4);
    assert_eq!(g.state.attackers.len(), 5);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|row| row.card == entrant && row.defender == Some(defender))
    );
    assert!(g.object_view(entrant).tapped);
    assert!(g.keywords(entrant).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.top_library_card(p), Some(second));
    resolve(&mut g);
    assert!(
        g.legal_actions()
            .contains(&Action::SelectLibrary { card: second })
    );
    branch(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Library);
    g.finish_cleanup();
    assert!(!g.keywords(entrant).contains(Keywords::INDESTRUCTIBLE));
}
