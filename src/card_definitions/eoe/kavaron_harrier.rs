// Direct typed behavior from the pinned Oracle and XMage sources.
use crate::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
        Instruction::CreateTokensThenCleanup {
            token: Card(5309),
            amount: AmountValue::Fixed(1),
            attacking: true,
            cleanup: TokenCleanup::EndCombatSacrifice,
        },
    ])],
    ..CardRules::EMPTY
};
