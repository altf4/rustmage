pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileControlledOrGraveyard,
                    filter: SacrificeFilter {
                        kinds: ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            &[Instruction::ReturnCraftedSourceTransformed],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
