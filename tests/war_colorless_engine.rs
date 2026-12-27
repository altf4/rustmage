use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const KIND_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellKindTax {
            kinds: u16::MAX,
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const ARTIFACT_INSTANT_SORCERY_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellKindTax {
            kinds: 16 | 8 | 4,
            generic: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn opposite_kind_taxes_fund_creature_and_artifact_spells_on_their_casters_turn() {
    let tax = Card::from_name("Short Bow").unwrap();
    let filtered = Card::from_name("Candy Trail").unwrap();
    let _scope =
        fixture_rules::activate(&[(tax, &KIND_TAX), (filtered, &ARTIFACT_INSTANT_SORCERY_TAX)]);
    for actor in [Player::P0, Player::P1] {
        let mut game = scenario(actor);
        let broad = spawn(&mut game, actor.other(), tax, Zone::Battlefield);
        spawn(&mut game, actor.other(), filtered, Zone::Battlefield);
        spawn(&mut game, actor, tax, Zone::Battlefield);
        for (name, specific, printed) in [
            ("Bear Cub", [0, 0, 0, 0, 1, 0], 1),
            ("Gingerbrute", [0; 6], 2),
        ] {
            let mut game = game.clone();
            let source = put(&mut game, actor, name, Zone::Hand);
            let mut insufficient = specific;
            insufficient[5] = printed + 1;
            game.state.players[actor.index()].mana = insufficient;
            reject(&mut game, Action::AnnounceCast { card: source });
            let mut exact = specific;
            exact[5] = printed + 2;
            game.state.players[actor.index()].mana = exact;
            cast(&mut game, source, None);
            settle(&mut game);
            assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
            assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        }
        game.move_object(broad, Zone::Graveyard);
        let creature = put(&mut game, actor, "Bear Cub", Zone::Hand);
        game.state.players[actor.index()].mana = [0, 0, 0, 0, 1, 1];
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
    }
}

const ANIMATE_AT_MANA_VALUE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::AnimateTargetsWithManaValueBaseUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn artifact_animation_uses_mana_value_and_ends_at_the_granting_controllers_next_turn() {
    let spell = Card::Shock;
    let _scope = fixture_rules::activate(&[(spell, &ANIMATE_AT_MANA_VALUE)]);
    for actor in [Player::P0, Player::P1] {
        let mut game = scenario(actor);
        let source = spawn(&mut game, actor, spell, Zone::Hand);
        let artifact = put(&mut game, actor.other(), "Candy Trail", Zone::Battlefield);
        cast(&mut game, source, Some(Target::Card(artifact)));
        settle(&mut game);
        assert_eq!(game.current_kinds(artifact) & 17, 17);
        assert_eq!(stats(&game, artifact), (1, 1));
        game.state.step = Step::End;
        for _ in 0..2 {
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.state.active, actor.other());
        assert_eq!(game.current_kinds(artifact) & 17, 17);
        game.state.step = Step::End;
        for _ in 0..2 {
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.state.active, actor);
        assert_eq!(game.current_kinds(artifact) & 17, 16);
    }
}

const LEGENDARY_REDUCTION: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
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
fn activation_reduction_counts_a_legendary_creature_planeswalker_once() {
    use rustmage_core::engine::characteristic_layers::AnimationTypeMode;

    let fixture = Card::from_name("Prismite").unwrap();
    let _scope = fixture_rules::activate(&[(fixture, &LEGENDARY_REDUCTION)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let source = spawn(&mut game, actor, fixture, Zone::Battlefield);
    let walker = put(
        &mut game,
        actor,
        "Mu Yanling, Sky Dancer",
        Zone::Battlefield,
    );
    let other_walker = put(
        &mut game,
        actor,
        "Chandra, Awakened Inferno",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    game.add_counter(other_walker, CounterKind::Loyalty, 4);
    put(
        &mut game,
        actor,
        "Kethis, the Hidden Hand",
        Zone::Battlefield,
    );
    put(&mut game, actor, "The Great Henge", Zone::Battlefield);
    put(&mut game, actor, "Bear Cub", Zone::Battlefield);
    put(
        &mut game,
        actor.other(),
        "Golos, Tireless Pilgrim",
        Zone::Battlefield,
    );
    game.change_object_form(
        game.object_ref(walker),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    assert_eq!(
        game.current_kinds(walker) & (1 | PLANESWALKER_KIND),
        1 | PLANESWALKER_KIND
    );
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[actor.index()].mana = [0; 6];
    reject(&mut game, announce.clone());
    game.state.players[actor.index()].mana[5] = 1;
    act(&mut game, announce);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.hand_count(actor), 1);
    assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
}
