pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(4, 4)],
    }],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::Not(&StatValue::CONTROLLER_CREATURES), 1),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(0)),
                &[Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreatureWithoutEquipment,
                    spec: &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Named(&["Spirit"]),
                        base: Some((4, 4)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: None,
                    base_size: None,
                }],
            )
        },
        ActivatedAbility::equip(generic(4)),
    ],
    ..CardRules::EMPTY
};
