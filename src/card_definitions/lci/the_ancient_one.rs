const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: true,
    unless: Some(StepGuard::at_least(
        StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
        8,
    )),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CombatRestriction(RESTRICTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        &[
            Instruction::draw(1),
            Instruction::DiscardOneReflexiveManaValue(0),
        ],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::DiscardedCardManaValue),
        )],
    }],
    ..CardRules::EMPTY
};
