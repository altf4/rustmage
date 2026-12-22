use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const FILTER_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const LOCK: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};
const LINKED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardLinked,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(2),
            },
            Instruction::LoseLifeScaled(
                PlayerSet::Opponent,
                AmountValue::LinkedExileCardsOfKinds(1),
            ),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::LinkedExileCardsOfKinds(1),
            ),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_mana_can_filter_the_last_generic_mana_to_fund_a_spell() {
    let artifact = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &FILTER_MANA), (Card::HillGiant, &LOCK)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, artifact, Zone::Graveyard);
    let shock = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let red = [0, 0, 0, 1, 0, 0];
    let colorless = [0, 0, 0, 0, 0, 1];
    let mana = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: colorless,
        counter_payment: Counters::default(),
        production: red,
    };
    g.state.players[p.index()].mana = [0; 6];
    assert!(
        !g.legal_actions().contains(&mana),
        "a paid mana filter needs an input"
    );
    reject(&mut g, mana.clone());
    g.state.players[p.index()].mana = colorless;
    let lock = spawn(&mut g, p.other(), Card::HillGiant, Zone::Battlefield);
    assert!(
        !g.legal_actions().contains(&mana),
        "a prohibited activation cannot exile its source"
    );
    reject(&mut g, mana.clone());
    assert!(
        !g.legal_actions()
            .contains(&Action::AnnounceCast { card: shock }),
        "casting preflight must respect graveyard exile locks"
    );
    reject(&mut g, Action::AnnounceCast { card: shock });
    g.move_object(lock, Zone::Hand);
    let mut manual = g.clone();
    act(&mut manual, mana.clone());
    assert_eq!(manual.object_view(source).zone, Zone::Exile);
    assert_eq!(manual.state.players[p.index()].mana, red);
    assert!(manual.state.stack.is_empty());
    reject(&mut g, Action::AnnounceCast { card: shock });
    act(&mut g, mana);
    assert_eq!(g.snapshot(), manual.snapshot());
    act(&mut g, Action::AnnounceCast { card: shock });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    act(&mut g, Action::PayCosts { payment: red });
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Exile);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn optional_exile_counts_only_still_linked_creature_cards_for_the_triggering_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LINKED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let first = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let noncreature = put(&mut g, p, "Island", Zone::Graveyard);
    let trigger = |g: &mut Game| {
        g.begin_step(Step::End);
        g.prepare_triggers();
    };
    trigger(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let select = |g: &Game, id| Action::SelectResolutionExile {
        object: g.object_ref(id),
    };
    let wrong = select(&g, noncreature);
    reject(&mut g, wrong);
    let a = select(&g, first);
    act(&mut g, a);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    trigger(&mut g);
    let suspended = g.snapshot();
    for (blink, remove, expected) in [(false, false, 2), (true, false, 2), (true, true, 1)] {
        g.restore(&suspended).unwrap();
        if blink {
            g.move_object(source, Zone::Exile);
            g.move_object(source, Zone::Battlefield);
        }
        if remove {
            g.move_object(first, Zone::Hand);
        }
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let b = select(&g, second);
        act(&mut g, b);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21 + expected);
        assert_eq!(g.state.players[p.other().index()].life, 19 - expected);
    }
}
