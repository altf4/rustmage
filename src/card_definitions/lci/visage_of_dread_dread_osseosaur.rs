pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandChoose {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            exile: false,
        }],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileCraftMaterials(CraftMaterials::Count {
                        minimum: 2,
                        maximum: Some(2),
                    }),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black]))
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
