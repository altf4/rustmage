use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::MayPayManaPlusX {
                cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
                skip: 1,
            },
            Instruction::CreateTokensThenCleanup {
                token: Card::from_catalogue_id(10915),
                amount: AmountValue::ResolutionManaPaid,
                attacking: true,
                cleanup: TokenCleanup::NextEndStepExile { ability: 1 },
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[
                Instruction::If {
                    guard: StepGuard::at_most(StatValue::HasCitysBlessing, 0),
                    skip: 1,
                },
                Instruction::ExileDelayedBattlefieldObjects,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
