pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Blue, ChoiceColor::Blue]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                tapped: Some(true),
                ..BattlefieldFilter::CREATURE
            }]),
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::ReturnToHand,
        }],
    )],
    ..CardRules::EMPTY
};
