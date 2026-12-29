// Only the cards in exile linked to this exact land can supply colors.
const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(3, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::ExileGraveTargetsLinked],
    }],
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::LinkedExileCardColor)],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
