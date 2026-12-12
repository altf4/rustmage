use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TOKENS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ControlledCreatureTokens,
    condition: None,
    power: Some(LiveStatValue::Fixed(3)),
    toughness: Some(LiveStatValue::Fixed(3)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const SLIME: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesWithoutSubtypeWithCounter {
        subtype: "Horror",
        counter: CounterKind::Slime,
    },
    power: Some(LiveStatValue::Fixed(2)),
    toughness: Some(LiveStatValue::Fixed(2)),
    ..TOKENS
};
const TOKEN_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveLiveAbilities(TOKENS),
            StaticAbilityFragment::LiveBase(0, TOKENS),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[TOKENS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SLIME_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveLiveAbilities(SLIME),
            StaticAbilityFragment::LiveBase(0, SLIME),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[SLIME],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn creature_token_removal_changes_decayed_and_base_size_and_retains_counter_modifiers() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TOKEN_SOURCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let printed = Card::from_name("Rot-Curse Rakshasa").unwrap();
    let group = [TokenGroupView {
        token: printed,
        amount: 1,
        tapped: false,
    }];
    let recipe = [Some(CopyRecipe::new(printed))];
    let friendly = g.create_copy_groups_inner(p, &group, &recipe, None)[0].card;
    assert!(!g.advance_entries());
    let enemy = g.create_copy_groups_inner(p.other(), &group, &recipe, None)[0].card;
    assert!(!g.advance_entries());
    let nontoken = spawn(&mut g, p, printed, Zone::Battlefield);
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    g.add_counter(friendly, CounterKind::PlusOne, 1);
    assert_eq!(
        g.stats(friendly),
        Stats {
            power: 4,
            toughness: 4
        }
    );
    assert!(
        !g.keywords(friendly)
            .intersects(Keywords::DECAYED.union(Keywords::TRAMPLE))
    );
    assert!(g.keywords(enemy).contains(Keywords::DECAYED));
    assert!(g.keywords(nontoken).contains(Keywords::TRAMPLE));
    let mut moved = g.clone();
    moved.record_control(moved.object_ref(friendly), p.other(), None);
    assert!(moved.keywords(friendly).contains(Keywords::DECAYED));
    g.move_object(source, Zone::Graveyard);
    assert!(g.keywords(friendly).contains(Keywords::DECAYED));
    assert_eq!(g.stats(friendly).power, g.stats(nontoken).power + 1);
}
#[test]
fn prior_slime_on_any_controllers_nonhorror_creature_suppresses_abilities_and_sets_its_base() {
    let provider = Card::from_name("Hullbreaker Horror").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &SLIME_SOURCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let marked = put(&mut g, p.other(), "Goldhound", Zone::Battlefield);
    let unmarked = put(&mut g, p, "Goldhound", Zone::Battlefield);
    g.add_counter(marked, CounterKind::Slime, 2);
    assert!(g.keywords(marked).contains(Keywords::FIRST_STRIKE));
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    g.add_counter(source, CounterKind::Slime, 1);
    assert_eq!(
        g.stats(source),
        Stats {
            power: 5,
            toughness: 5
        }
    );
    assert_eq!(
        g.stats(marked),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert!(!g.keywords(marked).contains(Keywords::FIRST_STRIKE));
    assert!(g.keywords(unmarked).contains(Keywords::FIRST_STRIKE));
    let second = spawn(&mut g, p.other(), provider, Zone::Battlefield);
    g.move_object(source, Zone::Exile);
    assert!(!g.keywords(marked).contains(Keywords::FIRST_STRIKE));
    g.move_object(second, Zone::Hand);
    assert_eq!(
        g.stats(marked),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert!(g.keywords(marked).contains(Keywords::FIRST_STRIKE));
}
