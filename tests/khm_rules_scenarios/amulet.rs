//! A wearer acquires its own static ability independently of its tapped status.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::engine::ability_evaluation::GrantedStaticRule;
use rustmage_core::{cards::*, engine::*};

const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(Stats {
                power: 0,
                toughness: 1,
            }),
            StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(
                Keywords::HEXPROOF,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Untap]),
    ..CardRules::EMPTY
};
const BLANK_ATTACHMENT: CardRules = CardRules {
    effect: Effect::Aura(one(object(0))),
    aura: Some(AuraSpec {
        kinds: 0,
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
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::RemoveAttachedAbilities],
    }],
    ..CardRules::EMPTY
};

fn equip(g: &mut Game, gear: CardId, wearer: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card: gear,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(wearer),
        },
    );
    pay(g);
    settle(g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(wearer)));
}
fn status(g: &Game, gear: CardId, wearer: CardId) -> (bool, bool) {
    let view = g.object_view(wearer);
    (
        view.static_grant_available(
            g.object_ref(gear),
            g.object_view(gear).card,
            GrantedStaticRule::UntappedSelfKeywords(Keywords::HEXPROOF),
        ),
        view.keywords.contains(Keywords::HEXPROOF),
    )
}
#[test]
fn tapping_keeps_the_static_ability_and_untapping_in_response_protects_the_wearer_again() {
    let gear_card = Card::from_name("Kor Halberd").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(gear_card, &GEAR), (opt, &UNTAP)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let gear = spawn(&mut g, p, gear_card, Zone::Battlefield);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let kill = put(&mut g, q, "Murder", Zone::Hand);
    let untap = put(&mut g, p, "Opt", Zone::Hand);
    equip(&mut g, gear, elf);
    assert_eq!(status(&g, gear, elf), (true, true));
    assert_eq!(status(&g, gear, other), (false, false));
    assert_eq!(stats(&g, elf), (1, 2));

    let mut untapped = g.clone();
    act(&mut untapped, Action::Pass);
    act(&mut untapped, Action::AnnounceCast { card: kill });
    reject(
        &mut untapped,
        Action::ChooseTarget {
            target: Target::Card(elf),
        },
    );
    act(
        &mut untapped,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );

    let tap = Action::TapMana { card: elf };
    let checkpoint = g.snapshot();
    let index = g
        .legal_actions()
        .iter()
        .position(|action| *action == tap)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, tap);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(status(&indexed, gear, elf), (true, true));
    assert!(g.object_view(elf).tapped);
    assert_eq!(status(&g, gear, elf), (true, false));
    act(&mut g, Action::Pass);
    cast(&mut g, kill, Some(Target::Card(elf)));
    let mut dies = g.clone();
    settle(&mut dies);
    assert_eq!(dies.object_view(elf).zone, Zone::Graveyard);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, untap, Some(Target::Card(elf)));
    settle(&mut g);
    assert_eq!(g.object_view(elf).zone, Zone::Battlefield);
    assert!(!g.object_view(elf).tapped);
    assert_eq!(status(&g, gear, elf), (true, true));
}

#[test]
fn reequipping_regrants_after_ability_removal_and_blanking_the_equipment_removes_the_grant() {
    let gear_card = Card::from_name("Kor Halberd").unwrap();
    let blank = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(gear_card, &GEAR), (blank, &BLANK_ATTACHMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let gear = spawn(&mut g, p, gear_card, Zone::Battlefield);
    equip(&mut g, gear, bear);
    let remove = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(status(&g, gear, bear), (false, false));
    assert_eq!(stats(&g, bear), (1, 2));

    equip(&mut g, gear, giant);
    assert_eq!(status(&g, gear, giant), (true, true));
    assert_eq!(stats(&g, bear), (1, 1));
    equip(&mut g, gear, bear);
    assert_eq!(status(&g, gear, bear), (true, true));
    assert_eq!(status(&g, gear, giant), (false, false));
    let removal = spawn(&mut g, p, blank, Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(gear)));
    settle(&mut g);
    assert_eq!(status(&g, gear, bear), (false, false));
    assert_eq!(stats(&g, bear), (1, 1));
    let cleanse = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, cleanse, Some(Target::Card(removal)));
    settle(&mut g);
    assert_eq!(status(&g, gear, bear), (true, true));
    assert_eq!(stats(&g, bear), (1, 2));
}
