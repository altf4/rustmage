pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCannotCastAbilityLinkedNames(
                0,
            )],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureBlocksOrBecomesBlocked,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileBlockingOpponentLinked(0),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
