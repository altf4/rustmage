//! Restrictions supplied by Auras and the defending player's permanents.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const COMPANY: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureCantAttackAlone],
    }],
    ..CardRules::EMPTY
};
const BLOCK: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureBlocksEachCombat],
    }],
    ..COMPANY
};
const DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackRequiresDefenderEnchantment],
    }],
    ..CardRules::EMPTY
};
fn attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}
fn aura(g: &mut Game, owner: Player, host: CardId) -> CardId {
    let id = put(g, owner, "Pin to the Earth", Zone::Battlefield);
    g.state.objects[id as usize].attached_to = Some(g.object_ref(host));
    id
}
#[test]
fn opposing_auras_restrict_the_bearers_attack_until_detachment() {
    let pin = Card::from_name("Pin to the Earth").unwrap();
    let _scope = fixture_rules::activate(&[(pin, &COMPANY)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let restriction = aura(&mut g, Q, first);
    attackers(&mut g);
    reject(&mut g, Action::Attack { card: first });
    let mut detached = g.clone();
    detached.move_object(restriction, Zone::Graveyard);
    act(&mut detached, Action::Attack { card: first });
    act(&mut detached, Action::FinishAttackers);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    aura(&mut g, Q, second);
    act(&mut g, Action::Attack { card: first });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: second });
    act(&mut g, Action::FinishAttackers);
}

#[test]
fn attached_block_requirement_counts_the_bearer_and_respects_eligibility() {
    let pin = Card::from_name("Pin to the Earth").unwrap();
    let _scope = fixture_rules::activate(&[(pin, &BLOCK)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let source = aura(&mut g, P, blocker);
    attackers(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
    let mut gone = g.clone();
    gone.move_object(source, Zone::Graveyard);
    act(&mut gone, Action::FinishBlockers);
    let mut tapped = g.clone();
    tapped.state.objects[blocker as usize].tapped = true;
    act(&mut tapped, Action::FinishBlockers);
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(blocker, attacker)]);
}

#[test]
fn attacking_requires_an_opposing_enchantment_or_even_a_foreign_aura_on_a_land() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &DEFENDER)]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, bear, Zone::Battlefield);
    let land = put(&mut g, Q, "Plains", Zone::Battlefield);
    let our_land = put(&mut g, P, "Forest", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Fertile Ground", Zone::Battlefield);
    g.state.objects[enchantment as usize].attached_to = Some(g.object_ref(our_land));
    attackers(&mut g);
    reject(&mut g, Action::Attack { card });
    let mut foreign_enchantment = g.clone();
    put(
        &mut foreign_enchantment,
        Q,
        "Glorious Anthem",
        Zone::Battlefield,
    );
    act(&mut foreign_enchantment, Action::Attack { card });
    g.state.objects[enchantment as usize].attached_to = Some(g.object_ref(land));
    act(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
}

#[test]
fn declaration_checks_reuse_all_enchantment_and_attachment_witnesses() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let pin = Card::from_name("Pin to the Earth").unwrap();
    let _scope = fixture_rules::activate(&[(bear, &DEFENDER), (pin, &COMPANY)]);
    for (providers, recipients) in [(40, 40), (40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(P);
        let bodies: Vec<_> = (0..recipients)
            .map(|_| spawn(&mut g, P, bear, Zone::Battlefield))
            .collect();
        for i in 0..providers {
            aura(&mut g, Q, bodies[i % recipients]);
        }
        attackers(&mut g);
        Game::limit_next_legality_check(200 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for (i, &id) in bodies.iter().enumerate() {
                    assert!(g.can_declare_attacker(P, id));
                    assert_eq!(
                        g.attack_declaration_has_company(&[Attacker {
                            card: id,
                            defender: Some(CombatDefender::Player(Q)),
                            blocked: false
                        }]),
                        i >= providers
                    );
                }
            })
        })
        .expect("avoid rescanning enchantments for each attacker");
    }
}
