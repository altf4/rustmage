// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
            &[Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            }],
        ),
        ActivatedAbility::equip(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached_creature(
                StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                1,
                0,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
