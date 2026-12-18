//! Separate trigger links, one-shot duration links and the owner of a returned card.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

const BAN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Spell),
            program: &[Instruction::ExileTargetsLinkedToSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCannotCastLinkedNames],
    }],
    ..CardRules::EMPTY
};
fn castable(g: &Game, id: CardId) -> bool {
    g.legal_actions()
        .iter()
        .any(|a| matches!(a,Action::Cast{card,..}|Action::AnnounceCast{card} if *card==id))
}
#[test]
fn exiled_spell_name_ban_ends_on_departure_or_when_the_exile_changes_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BAN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Hill Giant", Zone::Hand);
    let same = put(&mut g, p, "Hill Giant", Zone::Hand);
    let other = put(&mut g, p, "Divination", Zone::Hand);
    let lock = put(&mut g, p.other(), "Grizzly Bears", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    cast(&mut g, lock, None);
    resolve(&mut g);
    aim(&mut g, Target::Spell(spell));
    let mut early = g.clone();
    let removal = put(&mut early, p, "Murder", Zone::Hand);
    cast(&mut early, removal, Some(Target::Card(lock)));
    settle(&mut early);
    assert_eq!(early.object_view(spell).zone, Zone::Exile);
    assert!(castable(&early, same));
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert!(!castable(&g, same));
    assert!(castable(&g, other));
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Exile);
    assert!(castable(&stale, same));
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    resolve(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
    assert!(castable(&g, same));
}

const UNTIL_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 32,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 32,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[Instruction::ExileTargetUntilSecondTargetLeaves],
    ),
    ..CardRules::EMPTY
};
#[test]
fn a_second_target_is_the_exact_duration_anchor_and_must_still_be_legal() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &UNTIL_TARGET)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let anchor = put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(victim), Target::Card(anchor)]);
    for id in [anchor, victim] {
        let mut stale = g.clone();
        stale.move_object(id, Zone::Exile);
        stale.move_object(id, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.object_view(victim).zone, Zone::Battlefield);
    }
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let remove = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(anchor)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(g.object_view(victim).controller, p.other());
}
const BLOCK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEventPermanentUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};
#[test]
fn a_blocker_is_exiled_without_targeting_and_stays_if_the_attacker_leaves_early() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BLOCK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[blocker as usize].gained_keywords = Keywords::HEXPROOF;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    resolve(&mut g);
    act(&mut g, Action::Block { blocker, attacker });
    branch(&mut g, Action::FinishBlockers);
    let mut early = g.clone();
    early.move_object(attacker, Zone::Hand);
    settle(&mut early);
    assert_eq!(early.object_view(blocker).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Exile);
    assert!(g.state.attackers[0].blocked);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
    let remove = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(attacker)));
    settle(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Battlefield);
}
const RETURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnLinkedExileUnderControl],
    }],
    ..CardRules::EMPTY
};
#[test]
fn linked_returns_follow_the_death_trigger_controller_and_skip_stale_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let [fresh, stale] =
        ["Grizzly Bears", "Grizzly Bears"].map(|name| put(&mut g, p.other(), name, Zone::Exile));
    for id in [fresh, stale] {
        g.link_exile_to_ability(g.object_ref(source), None, g.object_ref(id));
    }
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    resolve(&mut g);
    g.move_object(stale, Zone::Hand);
    g.move_object(stale, Zone::Exile);
    settle(&mut g);
    let card = g.object_view(fresh);
    assert_eq!((card.zone, card.controller), (Zone::Battlefield, p));
    assert_eq!(g.object_view(stale).zone, Zone::Exile);
}

#[test]
fn a_duration_anchor_cannot_claim_another_abilitys_exile() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &UNTIL_TARGET)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let own_exile = put(&mut g, q, "Vampire Interloper", Zone::Battlefield);
    let other_exile = put(&mut g, q, "Vampire Nighthawk", Zone::Battlefield);
    let anchor = put(&mut g, p, "Circle of Confinement", Zone::Hand);
    cast(&mut g, anchor, None);
    resolve(&mut g);
    aim(&mut g, Target::Card(own_exile));
    settle(&mut g);
    assert_eq!(g.object_view(own_exile).zone, Zone::Exile);

    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(other_exile), Target::Card(anchor)],
    );
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(other_exile).zone, Zone::Exile);
    assert_eq!(g.state.exile_links.len(), 2);

    g.state.active = q;
    g.state.priority = q;
    for (name, life) in [("Vampire Nighthawk", 20), ("Vampire Interloper", 22)] {
        let next = put(&mut g, q, name, Zone::Hand);
        cast(&mut g, next, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life, "{name}");
    }
    let remove = put(&mut g, q, "Disenchant", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(anchor)));
    settle(&mut g);
    for id in [own_exile, other_exile] {
        let returned = g.object_view(id);
        assert_eq!((returned.zone, returned.controller), (Zone::Battlefield, q));
    }
    assert!(g.state.exile_links.is_empty());
}

#[test]
fn a_copied_enchantment_cannot_claim_exiles_bound_only_to_its_duration() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &UNTIL_TARGET)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let victim = put(&mut g, q, "Vampire Nighthawk", Zone::Battlefield);
    let anchor = put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
    let reference = g.object_ref(anchor);
    g.apply_temporary_copy(
        reference,
        CopyRecipe::new(Card::from_name("Circle of Confinement").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    assert!(g.copy_ability_origin(reference).is_some());
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(victim), Target::Card(anchor)]);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    g.state.active = q;
    g.state.priority = q;
    let next = put(&mut g, q, "Vampire Nighthawk", Zone::Hand);
    cast(&mut g, next, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);

    // Neither changing the copied abilities nor phasing is a zone change.
    g.apply_temporary_copy(
        reference,
        CopyRecipe::new(Card::from_name("Glorious Anthem").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    g.phase_out_batch(&[anchor]);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    g.phase_in_for_untap(p);
    assert_eq!(g.object_ref(anchor), reference);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    g.move_object(anchor, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
}
