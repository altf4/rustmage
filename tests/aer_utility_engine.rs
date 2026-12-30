//! Typed casting filters and guarded mana payments used by Aether Revolt.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const STATUARY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellImprovise(
            CastFilter::Nonartifact,
        )],
    }],
    ..CardRules::EMPTY
};

const INDUSTRY: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::Count(CountFilter::controlled(16)),
            minimum: 1,
        },
        cost: ActivationCost {
            tap: true,
            life: 1,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Choice {
            mask: 31,
            amount: 1,
        })],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn nonartifact_improvise_funds_a_creature_but_not_an_artifact_spell() {
    let actor = Player::P0;
    let definition = Card::from_name("Mind Stone").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &STATUARY)]);
    let mut game = scenario(actor);
    spawn(&mut game, actor, definition, Zone::Battlefield);
    let helper = put(&mut game, actor, "Ornithopter", Zone::Battlefield);
    let creature = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
    let artifact = spawn(&mut game, actor, definition, Zone::Hand);
    let green = [0, 0, 0, 0, 1, 0];
    game.state.players[actor.index()].mana = green;

    reject(&mut game, Action::AnnounceCast { card: artifact });
    act(&mut game, Action::AnnounceCast { card: creature });
    act(&mut game, Action::BeginImprovise);
    let object = game.object_ref(helper);
    act(&mut game, Action::ChooseImproviser { object });
    act(&mut game, Action::PayCosts { payment: green });
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert!(game.object_view(helper).tapped);
}

#[test]
fn artifact_guard_matches_priority_and_funding_and_spends_life() {
    let actor = Player::P1;
    let definition = Card::from_name("Tranquil Expanse").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &INDUSTRY)]);
    let mut game = scenario(actor);
    let land = spawn(&mut game, actor, definition, Zone::Battlefield);
    put(&mut game, actor.other(), "Ornithopter", Zone::Battlefield);
    let bolt = put(&mut game, actor, "Lightning Bolt", Zone::Hand);
    game.state.players[actor.index()].mana = [0; 6];

    reject(&mut game, Action::AnnounceCast { card: bolt });
    put(&mut game, actor, "Ornithopter", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: bolt });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(actor.other()),
        },
    );
    let red = [0, 0, 0, 1, 0, 0];
    act(
        &mut game,
        Action::ActivateMana {
            card: land,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: red,
        },
    );
    act(&mut game, Action::PayCosts { payment: red });
    settle(&mut game);
    assert!(game.object_view(land).tapped);
    assert_eq!(game.state.players[actor.index()].life, 19);
    assert_eq!(game.state.players[actor.other().index()].life, 17);
}
