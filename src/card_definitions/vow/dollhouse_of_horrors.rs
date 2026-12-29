pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter::CREATURE,
                }),
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::CreateCopyOfExileCost {
                exceptions: CopyExceptions {
                    base: Some((0, 0)),
                    artifact: true,
                    add_construct_subtype: true,
                    construct_bonuses: 1,
                    ..CopyExceptions::NONE
                },
                temporary_keywords: Keywords::HASTE,
            }],
        )
    }],
    ..CardRules::EMPTY
};
