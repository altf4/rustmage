use super::*;

const TROVE_RULE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Grizzly Bears"])
        .other(&["Arcane Signet"])
        .rules("Arcane Signet", &TROVE_RULE)
        .start(audit);
    trial.resolve("Grizzly Bears");
    trial.main_phase(2);
    trial.resolve("Arcane Signet");
    trial.main_phase(3);

    trial.until(K::Attackers);
    let attack = Action::Attack {
        card: trial.id("Grizzly Bears"),
    };
    trial.reject(Action::FinishAttackers);
    trial.act(attack.clone());
    trial.act(Action::CancelAttackDeclaration);
    trial.reject(Action::FinishAttackers);
    trial.act(attack);
    trial.act(Action::FinishAttackers);
    trial.until(K::Blockers);
    assert_eq!(trial.game().actor(), Some(P1));
}
