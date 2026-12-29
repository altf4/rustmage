// Complete Oracle and pinned XMage; direct typed behavior.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::StartYourEngines],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::OpponentSacrificeIfAbleElseDiscard {
            any: &[
                CostMatch::Kinds(CREATURE_KIND),
                CostMatch::Subtype("Vehicle"),
            ],
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControllerSpeed),
        )],
    )],
    ..CardRules::EMPTY
};
