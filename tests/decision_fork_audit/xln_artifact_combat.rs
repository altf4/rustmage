use super::*;

const TROVE_RULE: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Grizzly Bears"])
        .other(&["Ornithopter"])
        .rules("Ornithopter", &TROVE_RULE)
        .start(audit);
    trial.resolve("Grizzly Bears");
    trial.main_phase(2);
    trial.resolve("Ornithopter");
    assert_eq!(
        trial.game().object_view(trial.id("Ornithopter")).zone,
        Zone::Battlefield
    );
    trial.main_phase(3);

    trial.until(K::Attackers);
    assert_eq!(trial.game().defender_attack_requirements(P0), 1);
    let attack = Action::Attack {
        card: trial.id("Grizzly Bears"),
    };
    trial.reject(Action::FinishAttackers);
    trial.act(attack.clone());
    trial.act(Action::CancelAttackDeclaration);
    trial.reject(Action::FinishAttackers);
    trial.act(attack);
    trial.act(Action::FinishAttackers);
    assert_eq!(trial.game().state.attackers.len(), 1);
}
