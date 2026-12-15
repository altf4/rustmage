//! Library scans, subtype-conditioned cast permissions and delayed strict searches.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CAST_BATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(3),
            },
            Instruction::GrantExiledCreatureCastWhileControlPlaneswalker("Liliana"),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn permissions_are_exact_cast_only_and_check_the_current_provider() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CAST_BATCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let deeper = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    let instant = put(&mut g, p, "Shock", Zone::Library);
    cast(&mut g, spell, None);
    settle(&mut g);
    for id in [creature, land, instant] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.top_library_card(p), Some(deeper));
    let grants = g.observe(p).exile_permissions;
    assert_eq!(grants.len(), 1);
    assert!(grants[0].cast_only);
    assert_eq!(grants[0].object, g.object_ref(creature));
    assert_eq!(grants[0].expiry, ExilePlayExpiry::WhileExiled);
    let action = Action::AnnounceExile { card: creature };
    let opposing = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(opposing, CounterKind::Loyalty, 3);
    reject(&mut g, action.clone());
    let own = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(own, CounterKind::Loyalty, 3);
    reject(&mut g, Action::PlayLand { card: land });
    reject(&mut g, Action::AnnounceExile { card: instant });
    assert!(g.legal_actions().contains(&action));
    g.move_object(own, Zone::Graveyard);
    reject(&mut g, action.clone());
    let next = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(next, CounterKind::Loyalty, 3);
    let mut stale = g.clone();
    stale.move_object(creature, Zone::Graveyard);
    stale.move_object(creature, Zone::Exile);
    reject(&mut stale, action.clone());
    let mana = g.state.players[p.index()].mana;
    branch(&mut g, action);
    pay(&mut g);
    assert_ne!(g.state.players[p.index()].mana, mana);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
}

const CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::Kinds(1);
const TRADE_UP: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(TargetZone::Battlefield, 1, 0)),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::Exile,
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: CREATURE,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatchAboveManaValue {
                    filter: CREATURE,
                    bound: AmountValue::RememberedCount,
                },
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn public_scan_uses_pre_exile_value_and_skips_equal_creatures() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TRADE_UP)]);
    let p = Player::P1;
    for found in [true, false] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let target = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let deeper = put(&mut g, p, "Forest", Zone::Library);
        let hit = found.then(|| put(&mut g, p, "Hill Giant", Zone::Library));
        let spell_top = put(&mut g, p, "Divination", Zone::Library);
        let equal = put(&mut g, p, "Bear Cub", Zone::Library);
        let count = g.state.players[p.index()].library.len();
        cast(&mut g, spell, Some(Target::Card(target)));
        resolve(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        let seen = g.observe(p.other()).library_selection.unwrap();
        assert_eq!(seen.remaining.len(), if found { 3 } else { count });
        for card in [equal, spell_top] {
            reject(&mut g, Action::SelectLibrary { card });
        }
        if let Some(card) = hit {
            reject(&mut g, Action::FinishLibrarySelection);
            act(&mut g, Action::SelectLibrary { card });
        }
        branch(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        if let Some(card) = hit {
            assert_eq!(g.object_view(card).zone, Zone::Battlefield);
            assert_eq!(g.top_library_card(p), Some(deeper));
        }
        assert_eq!(
            g.state.players[p.index()].library.len(),
            count - usize::from(found)
        );
    }
}

const DEALERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PermanentsDealPowerDamageToPlayers {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            players: PlayerSet::Opponent,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_controlled_creature_deals_its_own_power_without_targeting() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DEALERS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[bear as usize].gained_keywords = Keywords::LIFELINK;
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let life = g.state.players[p.index()].life;
    let opposing = g.state.players[p.other().index()].life;
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 2);
    assert_eq!(g.state.players[p.other().index()].life, opposing - 5);
}

const EXILE_HITS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::Fixed(2),
                nonland: false,
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};
const EXILE_CHOICE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::Fixed(1),
                nonland: true,
            },
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::NonlandPermanent,
                skip: 4,
            },
            Instruction::May { skip: 2 },
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exile_scan_preserves_misses_and_stops_at_exact_permanent_count() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_HITS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let deeper = put(&mut g, p, "Bear Cub", Zone::Library);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let instant = put(&mut g, p, "Shock", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    cast(&mut g, spell, None);
    settle(&mut g);
    for card in [land, creature] {
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(g.object_view(instant).zone, Zone::Exile);
    assert_eq!(g.top_library_card(p), Some(deeper));
}

#[test]
fn a_choice_of_entry_or_hand_requires_a_legal_aura_attachment_on_resolution() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_CHOICE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let aura = put(&mut g, p, "Pacifism", Zone::Library);
    cast(&mut g, spell, None);
    let mut forced = g.clone();
    forced.move_object(bear, Zone::Hand);
    resolve(&mut forced);
    assert_eq!(forced.object_view(aura).zone, Zone::Hand);
    assert!(
        forced
            .observe(p.other())
            .known_hand
            .contains(&forced.object_ref(aura))
    );
    reject(&mut forced, Action::ChooseOptional { accept: false });

    resolve(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: false });
    let object = g.object_ref(bear);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}

#[test]
fn exile_scan_offers_only_the_public_nonland_hit_and_handles_a_miss() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_CHOICE)]);
    let p = Player::P1;
    for found in [true, false] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let hit = found.then(|| put(&mut g, p, "Grizzly Bears", Zone::Library));
        let instant = put(&mut g, p, "Shock", Zone::Library);
        let land = put(&mut g, p, "Island", Zone::Library);
        cast(&mut g, spell, None);
        resolve(&mut g);
        for card in [instant, land] {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        if let Some(hit) = hit {
            for accept in [true, false] {
                let mut child = g.clone();
                branch(&mut child, Action::ChooseOptional { accept });
                settle(&mut child);
                assert_eq!(
                    child.object_view(hit).zone,
                    if accept {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                );
                assert_eq!(
                    child
                        .observe(p.other())
                        .known_hand
                        .contains(&child.object_ref(hit)),
                    accept
                );
            }
        } else {
            settle(&mut g);
            assert_eq!(g.top_library_card(p), None);
        }
    }
}

const DELAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DelayNextCreatureSpell { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedSpellCastCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchCreatureBelowCastManaValue],
    }],
    ..CardRules::EMPTY
};
#[test]
fn next_creature_search_uses_actual_cast_value_and_is_one_shot() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DELAY)]);
    let p = Player::P1;
    for value in [0, 2] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let creature = put(&mut g, p, "Marketback Walker", Zone::Hand);
        let equal = put(&mut g, p, "Hill Giant", Zone::Library);
        let lower = put(&mut g, p, "Bear Cub", Zone::Library);
        let zero = put(&mut g, p, "Marketback Walker", Zone::Library);
        cast(&mut g, spell, None);
        settle(&mut g);
        act(&mut g, Action::AnnounceCast { card: creature });
        act(&mut g, Action::ChooseX { value });
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        resolve(&mut g);
        reject(&mut g, Action::ChooseSearch { card: equal });
        if value == 0 {
            for card in [zero, lower] {
                reject(&mut g, Action::ChooseSearch { card });
            }
        } else {
            assert!(
                g.legal_actions()
                    .contains(&Action::ChooseSearch { card: zero })
            );
            branch(&mut g, Action::ChooseSearch { card: lower });
        }
        let before = g.state.players[p.index()].library.clone();
        branch(&mut g, Action::FinishSearch);
        assert_ne!(g.state.players[p.index()].library, before);
        assert_eq!(
            g.object_view(lower).zone,
            if value == 0 {
                Zone::Library
            } else {
                Zone::Battlefield
            }
        );
        assert!(!g.object_view(lower).tapped);
        assert_eq!(g.object_view(creature).zone, Zone::Stack);
        settle(&mut g);
        let second = put(&mut g, p, "Hill Giant", Zone::Hand);
        cast(&mut g, second, None);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
    }
}
