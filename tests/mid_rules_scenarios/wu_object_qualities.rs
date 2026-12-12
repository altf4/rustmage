use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

#[test]
fn restricted_attacking_tokens_can_attack_an_opposing_walker_but_never_a_battle() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateTokenAttackingEachOpponent(
                Card::GrizzlyBears,
            )],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &SPELL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let siege = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
    let exact = g.object_ref(siege);
    g.set_battle_protector(exact, p.other());
    g.add_counter(siege, CounterKind::Defense, 8);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let spell = spawn(&mut g, p, opt, Zone::Hand);
    g.state.step = Step::Attackers;
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::ChooseMobilizeDefender {
            defender: CombatDefender::Battle(exact),
        },
    );
    reject(
        &mut g,
        Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Battle(exact),
        },
    );
    let walker = CombatDefender::Planeswalker(g.object_ref(walker));
    let choose_for = |g: &Game, defender| {
        [
            Action::ChooseMobilizeDefender { defender },
            Action::ChooseEntryAttackingDefender { defender },
        ]
        .into_iter()
        .find(|action| g.legal_actions().contains(action))
        .unwrap()
    };
    choose_for(&g, CombatDefender::Player(p.other()));
    let choice = choose_for(&g, walker);
    act(&mut g, choice);
    settle(&mut g);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.defender == Some(walker) && g.object_view(a.card).tapped)
    );
}

#[test]
fn disturb_is_a_removable_object_ability_and_search_uses_its_library_face() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::HasDisturb,
            }),
            &[Instruction::Exile],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &SPELL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Drogskol Infantry", Zone::Battlefield);
    let b = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(b),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    pay(&mut g);
    let exact = g.object_ref(a);
    g.remove_abilities_exact(&[exact], exact, p, AnimationDuration::Permanent);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Battlefield);
    let front = put(&mut g, p, "Drogskol Infantry", Zone::Library);
    let flashback = put(&mut g, p, "Faithful Mending", Zone::Library);
    let plain = put(&mut g, p, "Opt", Zone::Library);
    let filter = SearchFilter::AnyOf(&[SearchFilter::HasDisturb, SearchFilter::HasFlashback]);
    assert!(g.object_search_filter_matches(filter, front));
    assert!(g.object_search_filter_matches(filter, flashback));
    assert!(!g.object_search_filter_matches(filter, plain));
}

#[test]
fn discard_joins_subtype_or_disturb_without_doubling_or_requiring_a_creature() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::DiscardedSubtypeOrDisturb("Spirit"),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let spirit = put(&mut g, p, "Firdoch Core", Zone::Hand);
    let disturb = put(&mut g, p, "Drogskol Infantry", Zone::Hand);
    let both = put(&mut g, p, "Katilda, Dawnhart Martyr", Zone::Hand);
    let plain = put(&mut g, p, "Opt", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Firdoch Core", Zone::Hand);
    g.discard_batch(&[spirit, disturb, both, plain, enemy], None);
    assert_eq!(g.state.pending_triggers.len(), 3);
}
