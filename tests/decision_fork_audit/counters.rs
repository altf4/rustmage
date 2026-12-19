use super::*;
use Instruction::*;

const BODY: CardRules = opener(2, 2);
const KINDS: &[CounterKind] = &[CounterKind::Reach, CounterKind::Vigilance];
const SOURCE: CardRules = CardRules {
    enters: InitialCounters {
        plus_one: 130,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        ..ability(&[
            SourceCounterCost {
                kind: CounterKind::PlusOne,
            },
            ChooseSourceCounterKind(KINDS),
        ])
    }],
    ..BODY
};

pub(super) fn exercise(audit: &mut Audit) {
    source(audit);
    distribution(audit);
    recipient(audit);
    const TOKENS: CardRules = spell(&[
        CreateTokensScaledRememberEntrants {
            token: Card::DrakeToken,
            amount: AmountValue::Fixed(2),
            tapped: false,
        },
        ChooseCounterKindForEachRememberedEntrant(KINDS),
        Proliferate(AmountValue::Fixed(1)),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &TOKENS).start(audit);
    t.resolve("Opt");
    t.first(K::EntrantCounterKind);
    t.first(K::EntrantCounterKind);
    t.act(Action::FinishProliferate);
}

fn source(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears"])
        .rules("Grizzly Bears", &SOURCE)
        .start(audit);
    t.announce_ability("Grizzly Bears", 0);
    let choose = |amount| Action::ChooseSourceCounterAmount { amount };
    t.raw(choose(49), choose(131));
    t.act(choose(65));
    if t.kind() == K::PayCosts {
        t.pay()
    }
    t.pass();
    t.first(K::SourceCounterKind);
}

fn distribution(audit: &mut Audit) {
    const SHARES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 2,
                max: 2,
            }),
            &[DistributeCounters {
                total: 100,
                kind: CounterKind::PlusOne,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", &BODY)
        .rules("Bear Cub", &BODY)
        .rules("Opt", &SHARES)
        .start(audit);
    t.announce("Opt");
    t.target_card("Grizzly Bears");
    t.target_card("Bear Cub");
    let choose = |amount| Action::AllocateTargetAmount { amount };
    t.raw(choose(39), choose(100));
    t.act(choose(50));
    if t.kind() == K::TargetAmount {
        t.act(choose(50))
    }
    t.pay();
    t.pass();
}
fn recipient(audit: &mut Audit) {
    const ADJUST: CardRules = on_creature(&[
        ChooseTargetCounterKindToPut(&CounterPlacementChoice {
            options: KINDS,
            fixed: &[(CounterKind::PlusOne, 1)],
        }),
        ChooseTargetExistingCounterKindToPut,
        AdjustEachTargetCounterKind,
        RemoveAnyTargetCounters,
    ]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt"])
        .rules("Grizzly Bears", &SOURCE)
        .rules("Opt", &ADJUST)
        .start(audit);
    t.cast("Opt", Some(t.target("Grizzly Bears")));
    t.pass();
    t.first(K::TargetCounterKindToPut);
    t.first(K::TargetExistingCounterKindToPut);
    t.first(K::AdjustTargetCounters);
    t.first(K::AdjustTargetCounters);
    let remove = |n| Action::ChooseCounterRemoval {
        counters: Counters::of(CounterKind::PlusOne, n),
    };
    t.raw(remove(23), remove(200));
    t.first(K::TargetCounterRemoval);
}
