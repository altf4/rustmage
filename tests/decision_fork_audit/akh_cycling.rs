//! A cycling cost choice with seven actual cards in hand.

use super::*;

#[test]
fn akh_zero_mana_cycling_replays_the_discard_choice() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
        }],
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CyclingZeroManaAtHandSize(7)],
        }],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&[
        "Glorious Anthem",
        "Desert Cerodon",
        "Forest",
        "Island",
        "Plains",
        "Mountain",
    ])
    .rules("Glorious Anthem", &PROVIDER)
    .start(&mut audit);
    t.resolve("Glorious Anthem");
    t.pass();
    let land = t.id("Mountain");
    t.act(Action::PlayLand { card: land });
    assert_eq!(t.game().hand_count(P0), 7);
    let cycling = t.id("Desert Cerodon");
    t.act(Action::AnnounceActivate {
        card: cycling,
        ability: 0,
        counter_payment: Counters::default(),
    });
    assert_eq!(t.kind(), K::ActivationCost);
    let view = t.game().observe(P0);
    assert_eq!(view.cost_choices.len(), 2);
    assert!(t.game().observe(P1).cost_choices.is_empty());
    let free = view
        .cost_choices
        .iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::ZeroCycling))
        .unwrap();
    t.act(Action::ChooseActivationCost { cost: free.index });
    t.finish_payment();
    assert_eq!(t.game().object_view(cycling).zone, Zone::Graveyard);
    assert_eq!(t.game().hand_count(P0), 6);
    t.pass();
    assert_eq!(t.game().hand_count(P0), 7);
    drop(t);
    audit.check(&[K::ActivationCost]);
}
