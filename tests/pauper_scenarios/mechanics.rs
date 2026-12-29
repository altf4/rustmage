//! Exercise the shared rules with fixture identities, independently of the card batch.
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DRAW: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    ..CardRules::EMPTY
};

#[test]
fn printed_delve_works_without_a_battlefield_grant() {
    const RULES: CardRules = CardRules {
        extras: &CardExtras {
            has_delve: true,
            ..CardExtras::EMPTY
        },
        ..DRAW
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Quick Study").unwrap(), &RULES)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Quick Study", Zone::Hand);
        let fuel = put(&mut g, p, "Forest", Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Forest", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        reject(&mut g, Action::AnnounceCast { card });
        let other = put(&mut g, p, "Island", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, Action::AnnounceCast { card });
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        act(&mut g, Action::AnnounceCast { card });
        apply_raw_and_index(&mut g, Action::BeginDelve);
        act(&mut g, Action::ChooseCastCost { clause: 0 });
        let wrong = g.object_ref(enemy);
        reject(&mut g, Action::ChooseDelver { object: wrong });
        let first = g.object_ref(fuel);
        apply_raw_and_index(&mut g, Action::ChooseDelver { object: first });
        reject(&mut g, Action::ChooseDelver { object: first });
        assert!(g.observe(p).delve_choice.is_some());
        assert!(g.observe(p.other()).delve_choice.is_none());
        let second = g.object_ref(other);
        act(&mut g, Action::ChooseDelver { object: second });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(fuel).zone, Zone::Exile);
        assert_eq!(g.object_view(other).zone, Zone::Exile);
        assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    }
}

fn finish_copies(g: &mut Game) {
    for _ in 0..80 {
        g.prepare_triggers();
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::PayCosts { .. }
                    | Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::PayConspire { .. }
                    | Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishStackTargets
            )
        });
    }
    panic!("conspire did not resolve");
}

#[test]
fn printed_and_granted_conspire_are_distinct_optional_costs() {
    const PRINTED: CardRules = CardRules {
        extras: &CardExtras {
            has_conspire: true,
            ..CardExtras::EMPTY
        },
        ..DRAW
    };
    const GRANT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NoncreatureConspire],
        }],
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[
        (Card::from_name("Divination").unwrap(), &PRINTED),
        (Card::from_name("Short Bow").unwrap(), &GRANT),
    ]);
    let p = Player::P1;
    for (grant, paid) in [(false, 0), (false, 1), (true, 2)] {
        let mut g = scenario(p);
        if grant {
            put(&mut g, p, "Short Bow", Zone::Battlefield);
        }
        let card = put(&mut g, p, "Divination", Zone::Hand);
        let donors = [0; 4].map(|_| put(&mut g, p, "Fog Bank", Zone::Battlefield));
        act(&mut g, Action::AnnounceCast { card });
        let rows = g.observe(p).conspire_declarations;
        assert_eq!(rows.len(), 1 + usize::from(grant));
        assert!(rows[0].grant.printed);
        for i in 0..rows.len() {
            apply_raw_and_index(&mut g, Action::ChooseConspire { pay: i < paid });
        }
        finish_copies(&mut g);
        assert_eq!(
            donors
                .iter()
                .filter(|&&id| g.object_view(id).tapped)
                .count(),
            2 * paid
        );
        assert_eq!(g.hand_count(p), 2 * (paid + 1));
        assert_eq!(g.state.players[p.index()].spells_cast_this_turn, 1);
    }
}

#[test]
fn entry_color_excludes_the_fixed_mana_color() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::ColorExcept(ChoiceColor::Red)),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Shimmerdrift Vale").unwrap(), &LAND)]);
    let mut g = scenario(Player::P0);
    let card = put(&mut g, Player::P0, "Shimmerdrift Vale", Zone::Hand);
    act(&mut g, Action::PlayLand { card });
    let action = |color| Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(color),
    };
    let legal = g.legal_actions();
    for c in ChoiceColor::ALL {
        assert_eq!(legal.contains(&action(c)), c != ChoiceColor::Red);
    }
    reject(&mut g, action(ChoiceColor::Red));
    apply_raw_and_index(&mut g, action(ChoiceColor::Blue));
    assert_eq!(
        g.object_view(card).entry_choice,
        Some(EntryChoiceValue::Color(ChoiceColor::Blue))
    );
}

#[test]
fn creature_tokens_trigger_per_object_but_treasures_do_not() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureToken),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        }],
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for (name, count) in [("Patron of the Arts", 0), ("Krenko's Command", 2)] {
        let card = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, card, None);
        finish_copies(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, count);
    }
}

#[test]
fn excluded_characteristics_check_the_live_creature() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Nonsnow,
                },
                predicate: &TargetPredicate::WithoutColors(4),
            })),
            &[Instruction::Destroy],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Murder").unwrap(), &RULES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    let snow = put(&mut g, p.other(), "Ascendant Spirit", Zone::Battlefield);
    let black = put(&mut g, p.other(), "Bloodghast", Zone::Battlefield);
    let colorless = put(&mut g, p.other(), "Ornithopter", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    for id in [snow, black] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    crate::flows::choose_targets(&mut g, &[Target::Card(colorless)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(colorless).zone, Zone::Graveyard);
}

#[test]
fn stack_filters_distinguish_targeted_players_and_creatures() {
    const fn counter(rule: TargetRule) -> CardRules {
        CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(rule)),
                &[Instruction::Counter],
            ),
            ..CardRules::EMPTY
        }
    }
    const CREATURE: CardRules = counter(TargetRule::SpellTargetsPermanent {
        controller: CastRelation::Any,
        kinds: 1,
    });
    const PLAYER: CardRules = counter(TargetRule::SpellTargetsPlayer(CastRelation::Any));
    let _guard = fixture_rules::activate(&[
        (Card::from_name("Cancel").unwrap(), &CREATURE),
        (Card::from_name("Negate").unwrap(), &PLAYER),
    ]);
    let p = Player::P0;
    for aims_at_player in [false, true] {
        let mut g = scenario(p);
        let damage = put(&mut g, p, "Shock", Zone::Hand);
        let victim = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let creature = put(&mut g, p.other(), "Cancel", Zone::Hand);
        let player = put(&mut g, p.other(), "Negate", Zone::Hand);
        cast(
            &mut g,
            damage,
            Some(if aims_at_player {
                Target::Player(p)
            } else {
                Target::Card(victim)
            }),
        );
        act(&mut g, Action::Pass);
        let (legal, illegal) = if aims_at_player {
            (player, creature)
        } else {
            (creature, player)
        };
        reject(&mut g, Action::AnnounceCast { card: illegal });
        cast(&mut g, legal, Some(Target::Spell(damage)));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 20);
        assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
    }
}

#[test]
fn controlled_creature_spell_filter_rechecks_the_bound_object() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SpellTargetsPermanent {
                controller: CastRelation::You,
                kinds: 1,
            })),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Cancel").unwrap(), &COUNTER)]);
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut g = scenario(p);
        let damage = put(&mut g, p, "Shock", Zone::Hand);
        let unit = put(&mut g, owner, "Hill Giant", Zone::Battlefield);
        let response = put(&mut g, p.other(), "Cancel", Zone::Hand);
        cast(&mut g, damage, Some(Target::Card(unit)));
        act(&mut g, Action::Pass);
        if owner == p {
            reject(&mut g, Action::AnnounceCast { card: response });
        } else {
            cast(&mut g, response, Some(Target::Spell(damage)));
            settle(&mut g);
            assert_eq!(g.object_view(unit).damage, 0);
        }
    }
}

#[test]
fn attack_lock_leaves_blocking_alone_and_expires_at_cleanup() {
    const LOCK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::PreventTargetAttackThisTurn],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &LOCK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    let unit = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(unit)));
    settle(&mut g);
    assert!(g.combat_restricted(unit, true));
    assert!(!g.combat_restricted(unit, false));
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(!g.combat_restricted(unit, true));
}
