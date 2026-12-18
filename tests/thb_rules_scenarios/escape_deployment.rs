//! A delayed sacrifice is independent of the live provider of haste.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEPLOYER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            0,
            KeywordGrant {
                condition: None,
                requires_life_gain: false,
                filter: CreatureFilter {
                    relation: 0,
                    other: true,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                source_only: false,
                own_turn: false,
                keywords: Keywords::HASTE,
            },
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandPermanentSacrifice(SearchFilter::AllOf(
            &[
                SearchFilter::Creature,
                SearchFilter::AnyOf(&[SearchFilter::Colors(8), SearchFilter::Artifact]),
            ],
        ))],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn start(g: &mut Game, source: CardId) {
    branch(
        g,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn next_end_step(g: &mut Game, p: Player) {
    g.state.active = p;
    g.state.priority = p;
    g.state.step = Step::Main2;
    act(g, Action::Pass);
    branch(g, Action::Pass);
    settle(g);
}

#[test]
fn private_deployment_retains_only_the_exact_delayed_sacrifice_after_provider_departure() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DEPLOYER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let invalid =
        ["Grizzly Bears", "Short Bow", "Shock"].map(|name| put(&mut g, p, name, Zone::Hand));
    let mut empty = g.clone();
    start(&mut empty, source);
    assert!(empty.effect_choice_view(p.other()).is_none());
    branch(&mut empty, Action::DeclineHandEntry);
    assert!(empty.observe(p).delayed_sacrifices.is_empty());
    let red = put(&mut g, p, "Hill Giant", Zone::Hand);
    let artifact = put(&mut g, p, "Gingerbrute", Zone::Hand);
    start(&mut g, source);
    assert!(g.effect_choice_view(p.other()).is_none());
    for id in invalid {
        let object = g.object_ref(id);
        reject(&mut g, Action::PutHandPermanent { object });
    }
    let mut other = g.clone();
    branch(
        &mut other,
        Action::PutHandPermanent {
            object: g.object_ref(artifact),
        },
    );
    settle(&mut other);
    assert_eq!(other.object_view(artifact).zone, Zone::Battlefield);
    next_end_step(&mut other, p);
    assert_eq!(other.object_view(artifact).zone, Zone::Graveyard);

    let object = g.object_ref(red);
    branch(&mut g, Action::PutHandPermanent { object });
    settle(&mut g);
    assert!(g.keywords(red).contains(Keywords::HASTE));
    assert!(!g.keywords(source).contains(Keywords::HASTE));
    g.move_object(source, Zone::Exile);
    assert!(!g.keywords(red).contains(Keywords::HASTE));
    let mut blinked = g.clone();
    blinked.move_object(red, Zone::Exile);
    blinked.move_object(red, Zone::Battlefield);
    let mut stolen = g.clone();
    stolen.change_controller(g.object_ref(red), p.other());
    for game in [&mut g, &mut blinked, &mut stolen] {
        next_end_step(game, p.other());
        assert!(game.observe(p).delayed_sacrifices.is_empty());
    }
    assert_eq!(g.object_view(red).zone, Zone::Graveyard);
    assert_eq!(blinked.object_view(red).zone, Zone::Battlefield);
    assert_eq!(stolen.object_view(red).zone, Zone::Battlefield);
}
