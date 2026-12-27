use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    fixed_mana_plus_x(audit);
    token_redirection(audit);
}

fn fixed_mana_plus_x(audit: &mut Audit) {
    const PAY: CardRules = spell(&[
        Instruction::MayPayManaPlusX {
            cost: ManaCost {
                colored: [1, 2, 0, 0, 0, 0],
                generic: 0,
            },
            skip: 1,
        },
        Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &PAY).start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::ResolutionX);
    t.act(Action::ChooseX { value: 3 });
    assert_eq!(t.kind(), K::ResolutionMana);
    t.pick(|action| matches!(action, Action::PayResolutionMana { .. }));
    assert_eq!(t.game().state.players[P0.index()].life, 23);
}

fn token_redirection(audit: &mut Audit) {
    const REDIRECT: CardRules = spell(&[Instruction::RedirectOpponentsTokenCreationThisTurn]);
    const CREATE: CardRules = spell(&[Instruction::CreateTokensFor {
        players: PlayerSet::Opponent,
        token: Card::from_catalogue_id(5296),
        amount: 1,
        tapped: false,
    }]);
    let mut t = Deal::new(&["Opt", "Shock", "Consider"])
        .rules("Opt", &REDIRECT)
        .rules("Shock", &REDIRECT)
        .rules("Consider", &CREATE)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Shock");
    t.resolve("Consider");
    assert_eq!(t.game().actor(), Some(P1));
    let view = t.game().observe(P1).replacement_choice.unwrap();
    assert_eq!(view.token_redirections.len(), 2);
    t.act(Action::ChooseResolvedTokenReplacement {
        effect: view.token_redirections[1].id,
    });
    assert_eq!(t.game().controlled_token_ids(P0).count(), 1);
    assert_eq!(t.game().controlled_token_ids(P1).count(), 0);
}
