//! Added copiable triggers, base-stat exceptions and temporary grants to exact entrants.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::engine::temporary_copy::CopyDeadline;
use rustmage_core::{cards::*, engine::*};

const COPY: Instruction = Instruction::copy_tokens(Subject::Targets, 1);
const PERMANENT: TargetPlan = one(TargetRule::permanent(0, TargetRelation::Any));
const ORDINARY: CardRules = CardRules {
    effect: Effect::Spell(PERMANENT, &[COPY]),
    ..CardRules::EMPTY
};
const ENHANCED: CardRules = CardRules {
    effect: Effect::Spell(
        PERMANENT,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Red),
                minimum: 1,
                skip: 3,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Green),
                minimum: 1,
                skip: 2,
            },
            Instruction::CreateTargetCopyWithTrigger {
                ability: 0,
                nonlegendary: false,
            },
            Instruction::Skip(1),
            COPY,
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CopiedTemplate(&TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::SourceCreature,
        }),
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::OPPOSING_CREATURE,
            min: 0,
            max: 1,
        }),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};

fn tokens(g: &Game, p: Player) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
        .collect()
}

fn copy_with_spent_mana(g: &mut Game, p: Player, target: CardId, mana: Mana) {
    let spell = put(g, p, "Divination", Zone::Hand);
    g.state.players[p.index()].mana = mana;
    cast(g, spell, Some(Target::Card(target)));
    resolve(g);
}

fn copy_again(g: &mut Game, p: Player, target: CardId) {
    g.state.players[p.index()].mana = [8; 6];
    let spell = put(g, p, "Opt", Zone::Hand);
    cast(g, spell, Some(Target::Card(target)));
    resolve(g);
}

#[test]
fn echocasting_gives_the_targeted_player_the_chosen_copy_exceptions() {
    let p = Player::P0;
    let mut g = scenario(p);
    let original = put(&mut g, p, "The Notary Hobbits", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, original, None);
    resolve(&mut g);
    if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |act| matches!(act, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    let pair = tokens(&g, p);
    assert_eq!(pair.len(), 2);
    assert!(pair.iter().all(|t| t.controller == p && !t.is_legendary()));
    let spell = put(&mut g, p, "Echocasting Symposium", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    for (target, legendary) in [(original, true), (pair[0].id, false)] {
        let mut world = g.clone();
        branch(
            &mut world,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if world.legal_actions().contains(&Action::FinishTargets) {
            act(&mut world, Action::FinishTargets);
        }
        pay(&mut world);
        let mut lost = world.clone();
        lost.move_object(target, Zone::Exile);
        settle(&mut lost);
        assert!(tokens(&lost, p).iter().all(|t| t.controller == p));
        assert_eq!(lost.object_view(spell).zone, Zone::Exile);
        act(&mut world, Action::Pass);
        branch(&mut world, Action::Pass);
        settle(&mut world);
        let copies = tokens(&world, p);
        assert_eq!(copies.len(), 3);
        let received = copies.iter().find(|t| t.controller == p.other()).unwrap();
        assert_eq!(received.owner, p.other());
        assert_eq!(received.name, "The Notary Hobbits");
        assert_eq!(received.is_legendary(), legendary);
        assert_eq!(world.object_view(spell).zone, Zone::Exile);
        assert_eq!(world.observe(p).paradigms.len(), 1);
    }
}

#[test]
fn paid_colors_add_a_copiable_optional_fight_before_entry() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &ENHANCED),
        (Card::from_name("Opt").unwrap(), &ORDINARY),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 2);
    g.state.objects[bear as usize].tapped = true;
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    for mana in [[0, 1, 0, 1, 0, 1], [0, 1, 0, 0, 1, 1], [0, 1, 0, 0, 0, 2]] {
        let mut normal = g.clone();
        copy_with_spent_mana(&mut normal, p, bear, mana);
        settle(&mut normal);
        let made = tokens(&normal, p);
        assert_eq!(made.len(), 1);
        assert!(made[0].copied_triggers.is_none());
        assert_eq!(stats(&normal, made[0].id), (2, 2));
    }
    copy_with_spent_mana(&mut g, p, bear, [0, 1, 0, 1, 1, 0]);
    let created = tokens(&g, p);
    assert_eq!(created.len(), 1);
    let first = &created[0];
    assert!(!first.tapped && !first.attacking);
    assert_eq!(stats(&g, first.id), (2, 2));
    assert_eq!(
        first.copied_triggers.as_ref().unwrap().templates()[0].ability,
        0
    );
    for card in [bear, first.id] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    let mut declined = g.clone();
    branch(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    copy_again(&mut declined, p, first.id);
    let more = tokens(&declined, p);
    assert_eq!(more.len(), 2);
    assert_eq!(more[1].copied_triggers, first.copied_triggers);
    aim(&mut declined, Target::Card(giant));
    settle(&mut declined);
    assert_eq!(declined.object_view(giant).damage, 2);
    assert!(declined.on_battlefield(first.id));
    assert!(!declined.on_battlefield(more[1].id));
    aim(&mut g, Target::Card(giant));
    let mut absent = g.clone();
    absent.move_object(first.id, Zone::Exile);
    settle(&mut absent);
    assert_eq!(absent.object_view(giant).damage, 0);
    let mut changed = g.clone();
    changed.apply_temporary_copy(
        first.reference,
        CopyRecipe::new(Card::Forest),
        CopyDeadline::EndOfTurn,
    );
    settle(&mut changed);
    assert_eq!(changed.object_view(giant).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 2);
    assert!(!g.on_battlefield(first.id));
}

#[test]
fn an_enhanced_aura_needs_an_attachment_but_has_no_fight_on_entry() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &ENHANCED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    copy_with_spent_mana(&mut g, p, aura, [0, 1, 0, 1, 1, 0]);
    let object = g.object_ref(other);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].copied_triggers.is_some());
    assert_eq!(copies[0].attached_to, Some(object));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bear)));
}

const SMALL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(1),
            predicate: &TargetPredicate::Colors(1 | 4 | 8),
        }),
        &[
            Instruction::ExileAndCopyGraveyardCardRememberEntrants(&CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            }),
            Instruction::GrantRememberedCreaturesUntilNextTurn(Keywords::HASTE),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_copy_keeps_the_base_exception_but_only_the_original_doubled_group_gets_haste() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &SMALL),
        (Card::from_name("Opt").unwrap(), &ORDINARY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let doubler = put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let both = put(&mut g, p, "Ruby, Daring Tracker", Zone::Graveyard);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    assert!(g.legal_actions().contains(&target(both)));
    for id in [bear, foreign] {
        reject(&mut g, target(id));
    }
    branch(&mut g, target(giant));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(giant, Zone::Exile);
    stale.move_object(giant, Zone::Graveyard);
    settle(&mut stale);
    assert!(tokens(&stale, p).is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
    let created = tokens(&g, p);
    assert_eq!(created.len(), 2);
    for token in &created {
        assert_eq!(stats(&g, token.id), (1, 1));
        assert!(g.keywords(token.id).contains(Keywords::HASTE));
    }
    g.move_object(doubler, Zone::Graveyard);
    copy_again(&mut g, p, created[0].id);
    settle(&mut g);
    let all = tokens(&g, p);
    assert_eq!(all.len(), 3);
    assert_eq!(stats(&g, all[2].id), (1, 1));
    assert!(!g.keywords(all[2].id).contains(Keywords::HASTE));
    g.finish_cleanup();
    assert_eq!(g.state.active, p.other());
    for token in &created {
        assert!(g.keywords(token.id).contains(Keywords::HASTE));
    }
    g.finish_cleanup();
    assert_eq!(g.state.active, p);
    for token in &created {
        assert!(!g.keywords(token.id).contains(Keywords::HASTE));
        assert_eq!(stats(&g, token.id), (1, 1));
    }
}
