use super::*;

const KILL: CardRules = on_creature(&[Instruction::Destroy]);
const BODY: CardRules = opener(3, 3);

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Grizzly Bears", "Porcuparrot", "Opt"])
            .rules("Grizzly Bears", &BODY)
            .rules("Opt", &KILL)
            .start(audit);
        t.pick(|a| matches!(a, Action::AnnounceMutate { .. }));
        t.target_card("Grizzly Bears");
        t.finish_payment();
        t.pass();
        t.act(Action::ChooseMutationPlacement { on_top: false });
        t.cast("Opt", Some(t.target("Grizzly Bears")));
        t.pass();
        t.first(K::MergeOrdering);
    }
    {
        let legend = "Ludevic, Necrogenius";
        let mut t = Deal::new(&[legend, legend])
            .rules(legend, &BODY)
            .begin(audit);
        t.until(K::Legend);
        t.first(K::Legend);
    }
    meld(audit);
    order_departed_god_components(audit);
}

fn meld(audit: &mut Audit) {
    let vanille = "Vanille, Cheerful l'Cie";
    let fang = "Fang, Fearless l'Cie";
    let mut t = Deal::new(&[vanille, fang, "Opt"])
        .rules("Opt", &KILL)
        .start(audit);
    t.resolve(vanille);
    t.pass();
    t.first(K::EffectChoice);
    let victim = t.target(vanille);
    t.resolve(fang);
    // Their real meld trigger starts at the next precombat main phase.
    t.main_phase(3);
    t.mana();
    t.pass();
    t.pick(|a| matches!(a, Action::PayResolutionMana { .. }));
    t.first(K::EffectChoice);
    t.cast("Opt", Some(victim));
    t.pass();
    t.first(K::MeldOrdering);
}

fn order_departed_god_components(audit: &mut Audit) {
    const GOD: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
                Instruction::PutDepartedSourceNthFromTop(3),
            ],
        }],
        ..BODY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Porcuparrot", "Opt"])
        .rules("Grizzly Bears", &GOD)
        .rules("Opt", &KILL)
        .start(audit);
    let host = t.id("Grizzly Bears");
    let mutate = t.id("Porcuparrot");
    t.pick(|a| matches!(a, Action::AnnounceMutate { .. }));
    t.target_card("Grizzly Bears");
    t.finish_payment();
    t.pass();
    t.act(Action::ChooseMutationPlacement { on_top: false });
    t.cast("Opt", Some(t.target("Grizzly Bears")));
    t.pass();
    t.first(K::MergeOrdering);
    t.pass();
    assert_eq!(t.kind(), K::EffectOptional);
    let top: Vec<_> = t.game().state.players[P0.index()]
        .library
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(t.kind(), K::MergeOrdering);
    let order = t.game().observe(P0).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Library);
    assert!(t.game().observe(P1).merge_ordering_choice.is_none());
    let first = t.game().object_ref(mutate);
    t.act(Action::ChooseMergeOrder { first });
    let actual: Vec<_> = t.game().state.players[P0.index()]
        .library
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    assert_eq!(actual, [top[0], top[1], mutate, host]);
}
