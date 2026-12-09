use rustmage_core::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(16),
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::DestroyTargetsRememberCopies { minimum_x: 5 },
            Instruction::CreateRememberedCopiesThenCleanup {
                keywords: Keywords::HASTE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 0 },
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        targets_up_to_x: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
