pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::RevealTopIfDeployable {
                kinds: ARTIFACT_KIND | CREATURE_KIND | LAND_KIND,
                skip: 2,
            },
            Instruction::may(1),
            Instruction::DeployRevealedTopWithCharacteristics {
                counter: CounterKind::Manifestation,
                addition: CharacteristicAddition {
                    card_types: ENCHANTMENT_KIND,
                    creature_types: &[],
                    colors: 0,
                    duration: AnimationDuration::Permanent,
                },
            },
        ],
    )],
    ..CardRules::EMPTY
};
