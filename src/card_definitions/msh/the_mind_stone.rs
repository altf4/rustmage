// Full Oracle/XMage: harness is a noncopiable exact-permanent designation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::HarnessedTrigger(0)],
    }],
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White]))
            },
            &[Instruction::HarnessSource],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::YOUR_END_STEP),
        targets: TargetPlan::up_to(1, TargetRule::OTHER_NONLAND_PERMANENT_YOU_CONTROL),
        program: &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
