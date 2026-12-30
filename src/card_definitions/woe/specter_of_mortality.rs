// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyardCreaturesReflexive { ability: 1 },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::affect_group(
                BattlefieldGroup::OTHER_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: -1,
                    toughness: -1,
                    amount: AmountValue::ReflexiveSubjectCount,
                    keywords: Keywords::NONE,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
