// Actual exact graveyard-history batch; Food form and retained abilities exist as each card enters.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOpponentsBattlefieldGraveyardCardsAsFood],
    ),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::FOOD],
    ..CardRules::EMPTY
};
