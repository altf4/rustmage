pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND | LAND_KIND,
            TargetRelation::Any,
        )),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
                ..ActivationCost::mana(ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 0, 1],
                })
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
