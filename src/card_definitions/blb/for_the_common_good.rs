// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Token,
        }),
        &[
            Instruction::CreateCopyToken {
                players: PlayerSet::Controller,
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                tapped: false,
                exceptions: CopyExceptions::NONE,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Token],
                effect: BattlefieldGroupEffect::GrantUntilNextTurn(Keywords::INDESTRUCTIBLE),
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::TokensYouControl),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
