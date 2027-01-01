const TAP: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfAttacks,
    targets: one(TargetRule::OPPOSING_CREATURE),
    program: &[Instruction::Tap(Subject::Targets)],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TAP,
        TriggeredAbility {
            condition: TriggerCondition::AttachedAttacks,
            ..TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19766),
            ManaCost::with_symbols(6, &[ChoiceColor::White]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
