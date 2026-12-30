pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnUnblockedAttacker,
                    filter: SacrificeFilter {
                        subtype: Some("Rogue"),
                        ..SacrificeFilter::CREATURE
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                ))
            },
            &[Instruction::PutHandSourceAttackingChosenDefender],
        )
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::graveyard(
            PERMANENT_KINDS,
            TargetRelation::DamagedPlayer,
        )),
        program: &[
            Instruction::may(1),
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
        ],
    }],
    ..CardRules::EMPTY
};
