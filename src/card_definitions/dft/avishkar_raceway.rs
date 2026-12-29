// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::StartYourEngines],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceMaxSpeedActivation(1)],
        },
    ],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
