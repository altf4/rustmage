use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::ControlsPermanentSubtypeAny(&["Giant", "Wizard"]),
};
const ARCANIST: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    extras: &CardExtras {
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::InstantOrSorceryNameInOwnGraveyard,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn arcanist_reduction_is_one_for_either_type_and_search_uses_current_own_graveyard_names() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ARCANIST)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let arcanist = put(&mut game, player, "Hill Giant", Zone::Hand);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    let announce = Action::AnnounceCast { card: arcanist };
    reject(&mut game, announce.clone());
    put(&mut game, player, "Three Tree Mascot", Zone::Battlefield);
    act(&mut game, announce);
    assert_eq!(
        game.legal_actions()
            .iter()
            .filter_map(|action| match action {
                Action::PayCosts { payment } => Some(*payment),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [[0, 0, 0, 1, 0, 2]]
    );
    pay(&mut game);
    let witness = put(&mut game, player, "Opt", Zone::Graveyard);
    put(&mut game, player.other(), "Unsummon", Zone::Graveyard);
    put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let adventure = "Virtue of Persistence // Locthwain Scorn";
    put(&mut game, player, adventure, Zone::Graveyard);
    let available = put(&mut game, player, "Opt", Zone::Library);
    let mismatches = ["Grizzly Bears", "Unsummon", adventure]
        .map(|name| put(&mut game, player, name, Zone::Library));
    let mut remove_witness = game.clone();
    remove_witness.move_object(witness, Zone::Exile);
    for branch in [&mut game, &mut remove_witness] {
        for _ in 0..4 {
            act(branch, Action::Pass);
        }
        for card in mismatches {
            reject(branch, Action::ChooseSearch { card });
        }
    }
    reject(
        &mut remove_witness,
        Action::ChooseSearch { card: available },
    );
    let before = remove_witness.state.rng;
    act(&mut remove_witness, Action::FinishSearch);
    assert_ne!(remove_witness.state.rng, before);

    act(&mut game, Action::ChooseSearch { card: available });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(available).zone, Zone::Hand);
}
